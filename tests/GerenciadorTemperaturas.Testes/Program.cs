using GerenciadorTemperaturas.Core.Models;

int falhas = 0;
void Checar(string nome, bool ok, string detalhe = "")
{
    Console.WriteLine((ok ? "PASS " : "FAIL ") + nome + (detalhe.Length > 0 ? " | " + detalhe : ""));
    if (!ok) falhas++;
}

double cpu = Calculos.PercentualCpu(TimeSpan.TicksPerSecond * 2, 1.0, 12);
Checar("cpu dois nucleos em doze", Math.Abs(cpu - 16.6667) < 0.01, cpu.ToString("0.00"));

Checar("memoria MB", FormatacaoPtBr.MemoriaMB((long)(153.4 * 1048576)) == "153,4 MB", FormatacaoPtBr.MemoriaMB((long)(153.4 * 1048576)));
Checar("memoria detalhes K", FormatacaoPtBr.MemoriaDetalhes(1100L * 1024) == "1.100 K", FormatacaoPtBr.MemoriaDetalhes(1100L * 1024));
Checar("rede Mbps", FormatacaoPtBr.VelocidadeMbps(125000) == "1,0 Mbps", FormatacaoPtBr.VelocidadeMbps(125000));
Checar("disco zero", FormatacaoPtBr.VelocidadeMBs(1000) == "0 MB/s");
Checar("percentual total", FormatacaoPtBr.PercentualTotal(23.4) == "23%");
Checar("percentual processo zero", FormatacaoPtBr.PercentualProcesso(0.01) == "0%");
Checar("percentual processo um decimal", FormatacaoPtBr.PercentualProcesso(3.84) == "3,8%");

Checar("grupo svchost", Calculos.NomeDoGrupo(1234, "svchost.exe", "Host Process", "Serviço de Teste") == "Host de Serviço: Serviço de Teste");
Checar("grupo sistema", Calculos.NomeDoGrupo(4, "ntoskrnl.exe", "System", null) == "NT Kernel & System");
Checar("grupo amigavel", Calculos.NomeDoGrupo(99, "explorer.exe", "Explorador de Arquivos", null) == "Explorador de Arquivos");

Checar("mapa de calor zero", Calculos.FracaoMapaDeCalor(0, 100) == 0);
Checar("mapa de calor metade", Math.Abs(Calculos.FracaoMapaDeCalor(25, 100) - 0.5) < 0.001);

var item = new ProcessoLeitura { Pid = 4720, NomeExecutavel = "ApplicationFrameHost.exe", NomeAmigavel = "Host de Aplicação" };
Checar("busca por pid", Calculos.CorrespondeABusca(item, "4720"));
Checar("busca por nome", Calculos.CorrespondeABusca(item, "applicationframe"));
Checar("busca sem correspondencia", !Calculos.CorrespondeABusca(item, "zzzzinexistente"));

Console.WriteLine(falhas == 0 ? "TODOS PASSARAM" : ("FALHAS=" + falhas));
return falhas;
