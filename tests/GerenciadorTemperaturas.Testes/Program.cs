using GerenciadorTemperaturas.Core.Models;
using GerenciadorTemperaturas.Core.Sampling;

int falhas = 0;
void Checar(string nome, bool ok, string detalhe = "")
{
    Console.WriteLine((ok ? "PASS " : "FAIL ") + nome + (detalhe.Length > 0 ? " | " + detalhe : ""));
    if (!ok) falhas++;
}

if (args.Length > 0 && args[0] == "--dts")
{
    Console.OutputEncoding = System.Text.Encoding.UTF8;
    bool instalado = LibreHardwareMonitor.PawnIo.PawnIo.IsInstalled;
    Console.WriteLine($"PawnIO instalado={instalado} versao={LibreHardwareMonitor.PawnIo.PawnIo.Version}");
    using var dts = new DtsIntel();
    bool ok = dts.TentarLerPacote(out double tempDts);
    Console.WriteLine($"DTS pacote ok={ok} temp={(ok ? tempDts.ToString("0") + " C" : "invalido")}");
    using var sonda = new SensorSampler();
    var leitura = sonda.Ler();
    Console.WriteLine($"LHM cpuTem={leitura.CpuTemTemperatura} temp={(leitura.CpuTemTemperatura ? leitura.TemperaturaCpu.ToString("0") + " C" : "invalido")} pawnIoInstalado={leitura.PawnIoInstalado} versao={leitura.VersaoPawnIo} msg={leitura.Mensagem}");
    return ok ? 0 : 1;
}

if (args.Length > 0 && args[0] == "--vivo")
{
    Console.OutputEncoding = System.Text.Encoding.UTF8;
    Console.WriteLine("===== INFO SISTEMA =====");
    var info = InfoSistemaSampler.Ler();
    Console.WriteLine($"CPU={info.NomeCpu} | Nucleos={info.NucleosFisicos} | Logicos={info.ProcessadoresLogicos} | Base={info.VelocidadeBaseGhz} GHz | L1={info.CacheL1} L2={info.CacheL2} L3={info.CacheL3}");
    Console.WriteLine($"GPU={info.NomeGpu} | Placa={info.PlacaMae} | RAM slots={info.MemoriaSlotsUsados}/{info.MemoriaSlotsTotais} {info.MemoriaVelocidadeMts} MT/s {info.MemoriaFormato}");
    Console.WriteLine($"Windows={info.WindowsVersao}");

    Console.WriteLine("===== DESEMPENHO =====");
    using var ds = new DesempenhoSampler();
    for (int i = 0; i < 3; i++)
    {
        var d = ds.Amostrar();
        Console.WriteLine($"CPU={d.CpuPercentual:0.0}% Vel={d.CpuVelocidadeGhz:0.00} GHz | RAM={d.MemoriaPercentual:0.0}% ({d.MemoriaEmUsoBytes / 1048576.0:0.0}/{d.MemoriaTotalBytes / 1048576.0:0.0} MB) Conf={d.MemoriaConfirmadaBytes / 1048576.0:0.0} Cache={d.MemoriaEmCacheBytes / 1048576.0:0.0} Pag={d.MemoriaReservadaPaginavel / 1048576.0:0.0} NaoPag={d.MemoriaReservadaNaoPaginavel / 1048576.0:0.0}");
        Console.WriteLine($"GPU={d.GpuPercentual:0.0}% 3D={d.GpuMotor3d:0.0} Copy={d.GpuMotorCopy:0.0} Enc={d.GpuMotorEncode:0.0} Dec={d.GpuMotorDecode:0.0} Ded={d.GpuDedicadaBytes / 1048576.0:0} MB Comp={d.GpuCompartilhadaBytes / 1048576.0:0} MB Temp={d.GpuTemperatura:0} ({d.GpuTemTemperatura})");
        foreach (var disco in d.Discos)
            Console.WriteLine($"  DISCO {disco.Modelo} | {disco.Letra} | {disco.Tipo} | cap={disco.CapacidadeBytes / 1073741824.0:0} GB | ativ={disco.AtividadePercentual:0.0}% | L={disco.LeituraBytesPorSegundo / 1024:0} KB/s E={disco.EscritaBytesPorSegundo / 1024:0} KB/s | resp={disco.TempoRespostaMs:0.00} ms | sistema={disco.DiscoDoSistema}");
        foreach (var rede in d.Redes)
            Console.WriteLine($"  REDE {rede.Nome} | env={rede.EnvioBytesPorSegundo * 8 / 1000000:0.00} Mbps | rec={rede.RecebimentoBytesPorSegundo * 8 / 1000000:0.00} Mbps");
        Thread.Sleep(1000);
    }

    Console.WriteLine("===== SENSORES =====");
    using var ss = new SensorSampler();
    for (int i = 0; i < 3; i++)
    {
        var s = ss.Ler();
        Console.WriteLine($"Driver={s.DriverDisponivel} PawnIO={s.PidValido} CPU={s.TemperaturaCpu:0} ({s.CpuTemTemperatura}) GPU={s.TemperaturaGpu:0} ({s.GpuTemTemperatura}) Freq={s.FrequenciaCpuGhz:0.00} GHz PotCPU={s.PotenciaCpuW:0.0} W PotGPU={s.PotenciaGpuW:0.0} W ClockGPU={s.ClockGpuMhz:0} MHz Msg={s.Mensagem}");
        if (i == 2)
        {
            foreach (var grupo in new (string, List<LeituraSensor>)[]
            {
                ("PROCESSADOR", s.Processador), ("PLACA MAE", s.PlacaMae), ("GPU", s.PlacaDeVideo),
                ("ARMAZENAMENTO", s.Armazenamento), ("VENTOINHAS", s.Ventoinhas),
            })
            {
                Console.WriteLine("  [" + grupo.Item1 + "]");
                foreach (var leitura in grupo.Item2)
                    Console.WriteLine($"    {leitura.Nome} | {leitura.Hardware} | {leitura.SubHardware} | {leitura.Valor:0.0}{leitura.Unidade} | min={leitura.Minimo:0.0} max={leitura.Maximo:0.0} | {leitura.Fonte}");
            }
        }
        Thread.Sleep(1000);
    }
    Console.WriteLine("vivo ok");
    return 0;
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

Checar("dts tjmax dos bits 23:16", DtsIntel.TjMaxDoMsr(100UL << 16) == 100);
Checar("dts temperatura tjmax menos delta", DtsIntel.TemperaturaDe(100, 0x8000_0000UL | (48UL << 16)) == 52);
Checar("dts invalido sem bit de validade", DtsIntel.TemperaturaDe(100, 48UL << 16) is null);
Checar("dts tjmax zero invalido", DtsIntel.TjMaxDoMsr(0) is null);
Checar("pawnio ausente precisa instalar", SensorSampler.PrecisaInstalarPawnIo(false, ""));
Checar("pawnio antigo precisa instalar", SensorSampler.PrecisaInstalarPawnIo(true, "1.9.0.0"));
Checar("pawnio atual nao precisa instalar", !SensorSampler.PrecisaInstalarPawnIo(true, "2.2.0.0"));

var hist = new HistoricoSimples(4);
hist.Adicionar(1);
hist.Adicionar(2);
hist.Adicionar(3);
hist.Adicionar(4);
hist.Adicionar(5);
Checar("historico circular ultimo", hist.Ultimo == 5 && hist.Quantidade == 4);
var vetor = hist.ParaVetor();
Checar("historico circular ordem", vetor.SequenceEqual(new double[] { 2, 3, 4, 5 }), string.Join(",", vetor));

Console.WriteLine(falhas == 0 ? "TODOS PASSARAM" : ("FALHAS=" + falhas));
return falhas;
