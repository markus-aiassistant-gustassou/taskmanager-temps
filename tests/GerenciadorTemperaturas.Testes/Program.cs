using System.Diagnostics;
using GerenciadorTemperaturas.Core.Atualizacao;
using GerenciadorTemperaturas.Core.Models;
using GerenciadorTemperaturas.Core.Native;
using GerenciadorTemperaturas.Core.Sampling;
using GerenciadorTemperaturas.Testes;

int falhas = 0;
void Checar(string nome, bool ok, string detalhe = "")
{
    Console.WriteLine((ok ? "PASS " : "FAIL ") + nome + (detalhe.Length > 0 ? " | " + detalhe : ""));
    if (!ok) falhas++;
}

if (args.Length > 0 && args[0] == "--atualizacao")
{
    Console.OutputEncoding = System.Text.Encoding.UTF8;
    bool instalado = Atualizador.EstaInstalado(out string? pasta);
    Console.WriteLine($"versaoAtual={Atualizador.VersaoAtual()} instalado={instalado} pasta={pasta}");
    try
    {
        var resultado = await Atualizador.VerificarAsync();
        Console.WriteLine($"temAtualizacao={resultado.TemAtualizacao} tag={resultado.Info?.Tag} versaoNova={resultado.Info?.Versao} asset={resultado.Info?.Instalador?.Nome} tamanho={resultado.Info?.Instalador?.TamanhoBytes} sha256={resultado.Info?.Instalador?.Sha256}");
        Console.WriteLine("atualizacao ok");
        return 0;
    }
    catch (AtualizacaoException ex)
    {
        Console.WriteLine($"ATUALIZACAO_ERRO {ex.Message}");
        return 1;
    }
}

if (args.Length > 0 && args[0] == "--historico")
{
    Console.OutputEncoding = System.Text.Encoding.UTF8;
    Console.WriteLine($"tamanhosNativosCorretos={SrumApi.TamanhosCorretos()} ciclosPorSegundo={HistoricoSampler.LerCiclosPorSegundo():0}");
    var cronometro = System.Diagnostics.Stopwatch.StartNew();
    try
    {
        var leitura = HistoricoSampler.Ler();
        cronometro.Stop();
        Console.WriteLine($"escopoTodosUsuarios={leitura.IncluiContasSistema} desdeUtc={leitura.DesdeUtc:yyyy-MM-dd} itens={leitura.Itens.Count} tempoMs={cronometro.ElapsedMilliseconds}");
        foreach (var linhaHist in leitura.Itens.OrderByDescending(i => i.CpuSegundos).Take(10))
        {
            Console.WriteLine($"  {linhaHist.NomeExibicao} | cpu={FormatacaoPtBr.TempoCpu(linhaHist.CpuSegundos)} ({linhaHist.CpuSegundos:0}s) | rede={FormatacaoPtBr.UsoMB(linhaHist.BytesRede)} | notif={FormatacaoPtBr.UsoMB(linhaHist.BytesNotificacoes)} | tipo={linhaHist.Tipo} | caminho={linhaHist.CaminhoImagem}");
        }
        Console.WriteLine("historico ok");
        return 0;
    }
    catch (HistoricoIndisponivelException ex)
    {
        cronometro.Stop();
        Console.WriteLine($"HISTORICO_ERRO {ex.Message} tempoMs={cronometro.ElapsedMilliseconds}");
        return 1;
    }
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
Checar("percentual processo abaixo de um", FormatacaoPtBr.PercentualProcesso(0.4) == "0,4%", FormatacaoPtBr.PercentualProcesso(0.4));
Checar("memoria MB abaixo de um", FormatacaoPtBr.MemoriaMB(524288) == "0,5 MB", FormatacaoPtBr.MemoriaMB(524288));
Checar("disco MBs abaixo de um", FormatacaoPtBr.VelocidadeMBs(524288) == "0,5 MB/s", FormatacaoPtBr.VelocidadeMBs(524288));
Checar("rede Mbps abaixo de um", FormatacaoPtBr.VelocidadeMbps(62500) == "0,5 Mbps", FormatacaoPtBr.VelocidadeMbps(62500));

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

Checar("tempo cpu zero", FormatacaoPtBr.TempoCpu(0) == "0:00:00");
Checar("tempo cpu menos de um segundo", FormatacaoPtBr.TempoCpu(0.2) == "0:00:01");
Checar("tempo cpu 59 segundos", FormatacaoPtBr.TempoCpu(59.9) == "0:00:59");
Checar("tempo cpu horas longas", FormatacaoPtBr.TempoCpu(698594.7) == "194:03:14", FormatacaoPtBr.TempoCpu(698594.7));
Checar("uso MB zero", FormatacaoPtBr.UsoMB(0) == "0 MB");
Checar("uso MB um MB", FormatacaoPtBr.UsoMB(1048576) == "1,0 MB", FormatacaoPtBr.UsoMB(1048576));
Checar("uso MB mostra zero antes da virgula", FormatacaoPtBr.UsoMB(200000) == "0,2 MB", FormatacaoPtBr.UsoMB(200000));
Checar("tamanhos nativos srum", SrumApi.TamanhosCorretos());
Checar("periodo inicio 30 dias", HistoricoAgregador.PeriodoInicio(new DateTime(2026, 12, 29, 10, 0, 0, DateTimeKind.Utc)) == new DateTime(2026, 11, 29, 10, 0, 0, DateTimeKind.Utc));
Checar("segundos de cpu", Math.Abs(HistoricoAgregador.SegundosDeCpu(4_000_000_000, 1e9) - 4) < 0.001);

var camposTipo1 = new List<(uint Id, uint Tipo, ulong Valor)> { (3u, 1u, 0x1_0000_0300UL) };
Checar("valor campo tipo 1 guarda 64 bits", HistoricoAgregador.ValorDeCampo(camposTipo1, 3) == 0x1_0000_0300UL);
var camposTipo0 = new List<(uint Id, uint Tipo, ulong Valor)> { (3u, 0u, 0x1_0000_0300UL) };
Checar("valor campo tipo 0 trunca 32 bits", HistoricoAgregador.ValorDeCampo(camposTipo0, 3) == 0x300UL);
var camposTipo2 = new List<(uint Id, uint Tipo, ulong Valor)> { (3u, 2u, 123UL) };
Checar("valor campo tipo 2 ignorado", HistoricoAgregador.ValorDeCampo(camposTipo2, 3) == 0);

string chaveAntiga = HistoricoAgregador.ChaveDoAplicativo(TipoAplicativoHistorico.Programa, @"\Device\HarddiskVolume3\Users\G\App\app-1.2.3\App.exe");
string chaveNova = HistoricoAgregador.ChaveDoAplicativo(TipoAplicativoHistorico.Programa, @"\device\harddiskvolume3\users\g\app\app.exe");
Checar("chave programa ignora pasta de versao", chaveAntiga == chaveNova, chaveAntiga);
Checar("chave pacote usa familia", HistoricoAgregador.ChaveDoAplicativo(TipoAplicativoHistorico.Pacote, "Vendor.App_1.0.0.0_x64__abc") == "package:VENDOR.APP_ABC");
Checar("chave servico ignora maiusculas", HistoricoAgregador.ChaveDoAplicativo(TipoAplicativoHistorico.Servico, "DiagTrack") == HistoricoAgregador.ChaveDoAplicativo(TipoAplicativoHistorico.Servico, "diagtrack"));

var usuarioTeste = "S-1-5-21-1000";
var momentoTeste = new DateTime(2026, 12, 28, 10, 0, 0, DateTimeKind.Utc);
var registrosTeste = new List<RegistroUsoSrum>
{
    new() { Tipo = TipoAplicativoHistorico.Programa, NomeApp = @"\Device\HarddiskVolume3\App\App.exe", Sid = usuarioTeste, Ciclos = 3_000_000_000, BytesEnviados = 1000, BytesRecebidos = 5000, BytesNotificacoes = 2048, MomentoUtc = momentoTeste },
    new() { Tipo = TipoAplicativoHistorico.Programa, NomeApp = @"\device\harddiskvolume3\app\app.exe", Sid = usuarioTeste, Ciclos = 1_000_000_000, MomentoUtc = momentoTeste.AddHours(1) },
    new() { Tipo = TipoAplicativoHistorico.Servico, NomeApp = "DiagTrack", Sid = "S-1-5-18", BytesEnviados = 200, MomentoUtc = momentoTeste },
    new() { Tipo = TipoAplicativoHistorico.Pacote, NomeApp = "Vendor.App_1.0.0.0_x64__abc", Sid = usuarioTeste, BytesEnviados = 10, BytesRecebidos = 20, MomentoUtc = momentoTeste },
    new() { Tipo = TipoAplicativoHistorico.Programa, NomeApp = @"\Device\HarddiskVolume3\App\Outro.exe", Sid = "S-1-5-21-9999", Ciclos = 999_000_000_000, MomentoUtc = momentoTeste },
};
var agregados = HistoricoAgregador.Agregar(registrosTeste, 1e9,
    sid => HistoricoAgregador.EhSidIncluido(sid, usuarioTeste),
    caminhoNt => caminhoNt.Contains("App.exe", StringComparison.OrdinalIgnoreCase) ? @"C:\Apps\App.exe" : null,
    _ => "Aplicativo Amigável");
var programaAgregado = agregados.FirstOrDefault(i => i.Tipo == TipoAplicativoHistorico.Programa);
Checar("agregar soma programa", programaAgregado is not null && agregados.Count == 3 && Math.Abs(programaAgregado.CpuSegundos - 4) < 0.001 && programaAgregado.BytesEnviados == 1000 && programaAgregado.BytesRecebidos == 5000 && programaAgregado.BytesNotificacoes == 2048, programaAgregado is null ? "sem programa" : $"cpu={programaAgregado.CpuSegundos} env={programaAgregado.BytesEnviados} rec={programaAgregado.BytesRecebidos} notif={programaAgregado.BytesNotificacoes} total={agregados.Count}");
Checar("agregar nome amigavel", programaAgregado?.NomeExibicao == "Aplicativo Amigável", programaAgregado?.NomeExibicao ?? "");
Checar("agregar exclui outro usuario", agregados.All(i => !i.Nome.Contains("Outro")));
Checar("agregar mantem conta de sistema", agregados.Any(i => i.Nome == "DiagTrack"));
var agregadosSemResolver = HistoricoAgregador.Agregar(registrosTeste, 1e9,
    sid => HistoricoAgregador.EhSidIncluido(sid, usuarioTeste));
var programaSemResolver = agregadosSemResolver.FirstOrDefault(i => i.Tipo == TipoAplicativoHistorico.Programa);
Checar("agregar sem resolver injetado nao quebra", agregadosSemResolver.Count == 3 && programaSemResolver?.NomeExibicao == "App.exe" && programaSemResolver.CaminhoImagem == "", programaSemResolver?.NomeExibicao ?? "sem programa");
Checar("busca historico acerta", HistoricoAgregador.CorrespondeABusca("Aplicativo Amigável", "amigável"));
Checar("busca historico nao acerta", !HistoricoAgregador.CorrespondeABusca("Aplicativo Amigável", "zzzz"));

var contaAtual = ProcessoNativo.ObterConta(Environment.ProcessId);
Checar("conta do processo atual", contaAtual.Nome.Length > 0, contaAtual.Dominio + "\\" + contaAtual.Nome);
Checar("conta sistema traduz", Calculos.NomeContaExibicao("NT AUTHORITY", "SYSTEM", false) == "SISTEMA", Calculos.NomeContaExibicao("NT AUTHORITY", "SYSTEM", false));
Checar("conta sistema completa traduz", Calculos.NomeContaExibicao("NT AUTHORITY", "SYSTEM", true) == "SISTEMA", Calculos.NomeContaExibicao("NT AUTHORITY", "SYSTEM", true));
Checar("conta curta sem dominio", Calculos.NomeContaExibicao("DESKTOP-X", "pessoa.teste", false) == "pessoa.teste", Calculos.NomeContaExibicao("DESKTOP-X", "pessoa.teste", false));
Checar("conta completa com dominio", Calculos.NomeContaExibicao("DESKTOP-X", "pessoa.teste", true) == @"DESKTOP-X\pessoa.teste", Calculos.NomeContaExibicao("DESKTOP-X", "pessoa.teste", true));

Checar("tipo disco nvme", DesempenhoSampler.TipoDiscoDe("SSD", "NVMe", "qualquer") == "SSD (NVMe)", DesempenhoSampler.TipoDiscoDe("SSD", "NVMe", "qualquer"));
Checar("tipo disco hdd", DesempenhoSampler.TipoDiscoDe("HDD", "SATA", "x") == "HDD", DesempenhoSampler.TipoDiscoDe("HDD", "SATA", "x"));
Checar("tipo disco ssd", DesempenhoSampler.TipoDiscoDe("SSD", "SATA", "x") == "SSD", DesempenhoSampler.TipoDiscoDe("SSD", "SATA", "x"));
Checar("tipo disco desconhecido", DesempenhoSampler.TipoDiscoDe("", "", "x") == "Desconhecido", DesempenhoSampler.TipoDiscoDe("", "", "x"));
Checar("tipo disco nvme pelo modelo", DesempenhoSampler.TipoDiscoDe("", "SCSI", "Samsung 980 NVMe") == "SSD (NVMe)", DesempenhoSampler.TipoDiscoDe("", "SCSI", "Samsung 980 NVMe"));

byte[] sidValido = [1, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
byte[] sidTruncado = [1, 1, 0, 0, 0];
byte[] sidRevisao2 = [2, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
byte[] sidContaErrada = [1, 2, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
Checar("sid valido", SrumApi.SidValido(sidValido));
Checar("sid truncado invalido", !SrumApi.SidValido(sidTruncado));
Checar("sid revisao errada invalido", !SrumApi.SidValido(sidRevisao2));
Checar("sid contagem errada invalido", !SrumApi.SidValido(sidContaErrada));

using (var samplerTaxa = new DesempenhoSampler())
{
    samplerTaxa.LeitorContadorTeste = (_, contador, _) => contador switch
    {
        "Disk Read Bytes/sec" => 2097152,
        "Disk Write Bytes/sec" => 1048576,
        "Bytes Sent/sec" => 125000,
        "Bytes Received/sec" => 62500,
        _ => 0,
    };
    var taxa1 = samplerTaxa.Amostrar();
    var taxa2 = samplerTaxa.Amostrar();
    Checar("taxa disco estavel", taxa1.Discos.Count > 0
        && taxa1.Discos.All(d => d.LeituraBytesPorSegundo == 2097152 && d.EscritaBytesPorSegundo == 1048576)
        && taxa2.Discos.All(d => d.LeituraBytesPorSegundo == 2097152 && d.EscritaBytesPorSegundo == 1048576),
        taxa2.Discos.Count == 0 ? "sem disco" : $"l2={taxa2.Discos[0].LeituraBytesPorSegundo} e2={taxa2.Discos[0].EscritaBytesPorSegundo}");
    Checar("taxa rede estavel", taxa2.Redes.Count > 0
        && taxa2.Redes.Any(r => r.EnvioBytesPorSegundo == 125000 && r.RecebimentoBytesPorSegundo == 62500)
        && taxa2.Redes.All(r => r.EnvioBytesPorSegundo == 125000),
        taxa2.Redes.Count == 0 ? "sem rede" : $"e2={taxa2.Redes[0].EnvioBytesPorSegundo}");
}

var cronometroExterno = Stopwatch.StartNew();
string? saidaLenta = ProcessoExterno.Executar(@"C:\Windows\System32\cmd.exe", "/c ping -n 6 127.0.0.1 >nul", 600);
cronometroExterno.Stop();
Checar("processo externo respeita limite", saidaLenta is null && cronometroExterno.ElapsedMilliseconds < 3000, cronometroExterno.ElapsedMilliseconds + "ms");
string? saidaRapida = ProcessoExterno.Executar(@"C:\Windows\System32\cmd.exe", "/c echo ola-teste", 5000);
Checar("processo externo le saida", saidaRapida is not null && saidaRapida.Contains("ola-teste"), saidaRapida ?? "null");

falhas += await AtualizacaoTestes.RodarAsync();
falhas += TemaTestes.Rodar();

Console.WriteLine(falhas == 0 ? "TODOS PASSARAM" : ("FALHAS=" + falhas));
return falhas;
