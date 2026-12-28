namespace GerenciadorTemperaturas.Core.Models;

public sealed class HistoricoSimples
{
    private readonly double[] _valores;
    private int _inicio;
    private int _quantidade;

    public HistoricoSimples(int capacidade)
    {
        _valores = new double[Math.Max(1, capacidade)];
    }

    public int Capacidade => _valores.Length;
    public int Quantidade => _quantidade;
    public double Ultimo => _quantidade == 0 ? 0 : _valores[(_inicio + _quantidade - 1) % _valores.Length];

    public void Adicionar(double valor)
    {
        if (_quantidade < _valores.Length)
        {
            _valores[(_inicio + _quantidade) % _valores.Length] = valor;
            _quantidade++;
        }
        else
        {
            _valores[_inicio] = valor;
            _inicio = (_inicio + 1) % _valores.Length;
        }
    }

    public void Limpar()
    {
        _inicio = 0;
        _quantidade = 0;
    }

    public double[] ParaVetor()
    {
        var vetor = new double[_quantidade];
        for (int i = 0; i < _quantidade; i++)
        {
            vetor[i] = _valores[(_inicio + i) % _valores.Length];
        }
        return vetor;
    }

    public double Media()
    {
        if (_quantidade == 0) return 0;
        double soma = 0;
        for (int i = 0; i < _quantidade; i++) soma += _valores[i];
        return soma / _quantidade;
    }

    public double Maximo()
    {
        double maior = 0;
        for (int i = 0; i < _quantidade; i++)
        {
            if (_valores[i] > maior) maior = _valores[i];
        }
        return maior;
    }
}
