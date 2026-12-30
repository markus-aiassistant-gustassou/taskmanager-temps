using System.Collections.ObjectModel;

namespace GerenciadorTemperaturas.Core.Models;

/// <summary>
/// Ajusta uma ObservableCollection ao alvo com remoções, inserções e
/// movimentos mínimos, preservando a identidade dos objetos já presentes.
/// </summary>
internal static class DiffLista
{
    public static bool Aplicar(ObservableCollection<object> destino, IReadOnlyList<object> alvo)
    {
        if (destino.Count == alvo.Count)
        {
            bool iguais = true;
            for (int i = 0; i < destino.Count; i++)
            {
                if (!ReferenceEquals(destino[i], alvo[i])) { iguais = false; break; }
            }
            if (iguais) return false;
        }

        var desejados = new HashSet<object>(ReferenceEqualityComparer.Instance);
        foreach (object item in alvo) desejados.Add(item);

        for (int i = destino.Count - 1; i >= 0; i--)
        {
            if (!desejados.Contains(destino[i])) destino.RemoveAt(i);
        }

        for (int i = 0; i < alvo.Count; i++)
        {
            if (i < destino.Count && ReferenceEquals(destino[i], alvo[i])) continue;
            int existente = -1;
            for (int j = i + 1; j < destino.Count; j++)
            {
                if (ReferenceEquals(destino[j], alvo[i])) { existente = j; break; }
            }
            if (existente >= 0) destino.Move(existente, i);
            else destino.Insert(i, alvo[i]);
        }

        while (destino.Count > alvo.Count) destino.RemoveAt(destino.Count - 1);
        return true;
    }
}
