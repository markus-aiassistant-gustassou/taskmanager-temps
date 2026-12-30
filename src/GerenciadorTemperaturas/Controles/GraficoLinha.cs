using System.Globalization;
using System.Windows;
using System.Windows.Media;
using GerenciadorTemperaturas.Core.Models;

namespace GerenciadorTemperaturas.Controles;

public sealed class GraficoLinha : FrameworkElement
{
    public sealed class Serie
    {
        public List<double> Valores { get; } = new();
        public Brush Cor { get; set; } = Brushes.DodgerBlue;
        public Brush Preenchimento { get; set; } = Brushes.Transparent;
        public string Nome { get; set; } = "";
        public double Espessura { get; set; } = 1.3;
        public bool Tracejada { get; set; }

        internal Pen? CanetaCache;
        internal Brush? CanetaCorCache;
        internal double CanetaEspessuraCache = -1;
        internal bool CanetaTracejadaCache;
    }

    private Pen? _canetaGrade;
    private Brush? _canetaGradeCor;

    public List<Serie> Series { get; } = new();
    public int Capacidade { get; set; } = 60;
    public double Maximo { get; set; } = 100;
    public bool MostrarGrade { get; set; } = true;
    public bool MostrarRotuloMaximo { get; set; } = true;
    public string RotuloMaximo { get; set; } = "";
    public string TextoVazio { get; set; } = "";
    public Brush CorGrade { get; set; } = Brushes.Gray;
    public Brush CorFundo { get; set; } = Brushes.Transparent;
    public Brush CorTexto { get; set; } = Brushes.Gray;
    public bool PreencherArea { get; set; } = true;

    public void DefinirSeries(params Serie[] series)
    {
        Series.Clear();
        Series.AddRange(series);
        InvalidateVisual();
    }

    public void AtualizarSeries(params HistoricoSimples[] historicos)
    {
        for (int i = 0; i < Series.Count && i < historicos.Length; i++)
        {
            Series[i].Valores.Clear();
            Series[i].Valores.AddRange(historicos[i].ParaVetor());
        }
        InvalidateVisual();
    }

    public void AdicionarPonto(params double[] valores)
    {
        for (int i = 0; i < Series.Count && i < valores.Length; i++)
        {
            var s = Series[i];
            s.Valores.Add(valores[i]);
            if (s.Valores.Count > Capacidade)
            {
                s.Valores.RemoveAt(0);
            }
        }
        InvalidateVisual();
    }

    public void LimparSeries()
    {
        foreach (var s in Series)
        {
            s.Valores.Clear();
        }
        InvalidateVisual();
    }

    protected override void OnRender(DrawingContext dc)
    {
        double w = ActualWidth;
        double h = ActualHeight;
        if (w < 4 || h < 4) return;
        dc.DrawRectangle(CorFundo, null, new Rect(0, 0, w, h));

        if (MostrarGrade)
        {
            if (_canetaGrade is null || !ReferenceEquals(_canetaGradeCor, CorGrade))
            {
                _canetaGrade = new Pen(CorGrade, 0.8);
                _canetaGrade.Freeze();
                _canetaGradeCor = CorGrade;
            }
            var caneta = _canetaGrade;
            for (int i = 1; i < 10; i++)
            {
                double x = w * i / 10.0;
                dc.DrawLine(caneta, new Point(x, 0), new Point(x, h));
            }
            for (int i = 1; i < 10; i++)
            {
                double y = h * i / 10.0;
                dc.DrawLine(caneta, new Point(0, y), new Point(w, y));
            }
        }

        if (Series.Count == 0 || Series.All(s => s.Valores.Count == 0))
        {
            if (!string.IsNullOrEmpty(TextoVazio))
            {
                var texto = new FormattedText(TextoVazio, CultureInfo.GetCultureInfo("pt-BR"), FlowDirection.LeftToRight,
                    new Typeface("Segoe UI"), 12, CorTexto, VisualTreeHelper.GetDpi(this).PixelsPerDip);
                dc.DrawText(texto, new Point((w - texto.Width) / 2, (h - texto.Height) / 2));
            }
            return;
        }

        double max = Maximo <= 0 ? 100 : Maximo;
        double passo = w / Math.Max(1, Capacidade - 1);
        double inicio = w - passo * (Series[0].Valores.Count - 1);

        foreach (var serie in Series)
        {
            int n = serie.Valores.Count;
            if (n == 0) continue;
            var pontos = new StreamGeometry();
            using (var ctx = pontos.Open())
            {
                double x0 = inicio;
                double y0 = h - Math.Clamp(serie.Valores[0] / max, 0, 1) * (h - 1);
                ctx.BeginFigure(new Point(x0, y0), false, false);
                for (int i = 1; i < n; i++)
                {
                    double x = inicio + i * passo;
                    double y = h - Math.Clamp(serie.Valores[i] / max, 0, 1) * (h - 1);
                    ctx.LineTo(new Point(x, y), true, true);
                }
            }
            if (PreencherArea && serie.Preenchimento is not null)
            {
                var area = new StreamGeometry();
                using (var ctx = area.Open())
                {
                    ctx.BeginFigure(new Point(inicio, h), true, true);
                    for (int i = 0; i < n; i++)
                    {
                        double x = inicio + i * passo;
                        double y = h - Math.Clamp(serie.Valores[i] / max, 0, 1) * (h - 1);
                        ctx.LineTo(new Point(x, y), false, false);
                    }
                    ctx.LineTo(new Point(inicio + (n - 1) * passo, h), false, false);
                }
                area.Freeze();
                dc.DrawGeometry(serie.Preenchimento, null, area);
            }
            pontos.Freeze();
            Pen canetaSerie;
            if (serie.CanetaCache is not null
                && ReferenceEquals(serie.CanetaCorCache, serie.Cor)
                && serie.CanetaEspessuraCache == serie.Espessura
                && serie.CanetaTracejadaCache == serie.Tracejada)
            {
                canetaSerie = serie.CanetaCache;
            }
            else
            {
                canetaSerie = new Pen(serie.Cor, serie.Espessura);
                if (serie.Tracejada) canetaSerie.DashStyle = DashStyles.Dash;
                canetaSerie.Freeze();
                serie.CanetaCache = canetaSerie;
                serie.CanetaCorCache = serie.Cor;
                serie.CanetaEspessuraCache = serie.Espessura;
                serie.CanetaTracejadaCache = serie.Tracejada;
            }
            dc.DrawGeometry(null, canetaSerie, pontos);
        }
    }
}
