# Índice de funções

Gerado a partir das assinaturas do código. Atualizar no mesmo commit de quem mudar estas funções.

## `Agenda.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `EstaAtiva` | 17-20 | `` | Método esta ativa. |
| `ColetaDe` | 22-33 | `Pagina pagina` | Método coleta de. |
| `PararTodosTemporizadores` | 35-40 | `` | Método parar todos temporizadores. |
| `PausarColetas` | 42-52 | `` | Método pausar coletas. |
| `AtualizarPausaPorVisibilidade` | 53-66 | `` | Método atualizar pausa por visibilidade. |
| `BtnPausar_Click` | 68-71 | `object sender, RoutedEventArgs e` | Método btn pausar click. |
| `AlternarPausa` | 73-85 | `` | Método alternar pausa. |
| `AtualizarUiPausa` | 87-99 | `` | Método atualizar ui pausa. |
| `ColetarUmaVez` | 100-122 | `` | Método coletar uma vez. |
| `Janela_PreviewKeyDown` | 124-158 | `object sender, KeyEventArgs e` | Método janela preview key down. |
| `EstaEmCampoDigitavel` | 160-170 | `` | Método esta em campo digitavel. |

## `MainWindow.Arvore.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `PassaFiltrosRapidos` | 17-20 | `ProcessoLeitura item` | Método passa filtros rapidos. |
| `ReconstruirArvore` | 22-74 | `` | Método reconstruir arvore. |
| `BtnModoLista_Click` | 76-82 | `object sender, RoutedEventArgs e` | Método btn modo lista click. |
| `AtualizarBotaoModoLista` | 84-90 | `` | Método atualizar botao modo lista. |
| `BtnFiltrar_Click` | 92-98 | `object sender, RoutedEventArgs e` | Método btn filtrar click. |
| `ObterMenuFiltros` | 100-133 | `` | Método obter menu filtros. |
| `AtualizarTextoFiltro` | 135-140 | `` | Método atualizar texto filtro. |
| `ArvoreExpandir_Click` | 142-150 | `object sender, RoutedEventArgs e` | Método arvore expandir click. |

## `MainWindow.Bandeja.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `IniciarBandeja` | 17-22 | `` | Método iniciar bandeja. |
| `CriarBandeja` | 24-41 | `` | Método criar bandeja. |
| `RestaurarDaBandeja` | 43-57 | `` | Método restaurar da bandeja. |
| `Janela_StateChanged` | 59-72 | `object? sender, EventArgs e` | Método janela state changed. |
| `Janela_Deactivated` | 74-93 | `object? sender, EventArgs e` | Método janela deactivated. |

## `MainWindow.Config.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `CmbTema_SelectionChanged` | 18-32 | `object sender, SelectionChangedEventArgs e` | Método cmb tema selection changed. |
| `CmbPaginaInicial_SelectionChanged` | 34-42 | `object sender, SelectionChangedEventArgs e` | Método cmb pagina inicial selection changed. |
| `CmbVelocidade_SelectionChanged` | 44-56 | `object sender, SelectionChangedEventArgs e` | Método cmb velocidade selection changed. |
| `ChkSempreVisivel_Changed` | 58-67 | `object sender, RoutedEventArgs e` | Método chk sempre visivel changed. |
| `ChkOpcoes_Changed` | 69-91 | `object sender, RoutedEventArgs e` | Método chk opcoes changed. |
| `BtnVerificarAtualizacao_Click` | 93-136 | `object sender, RoutedEventArgs e` | Método btn verificar atualizacao click. |
| `BtnInstalarAtualizacao_Click` | 138-189 | `object sender, RoutedEventArgs e` | Método btn instalar atualizacao click. |

## `MainWindow.Detalhes.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `AbrirDetalhes` | 16-29 | `ProcessoLinha linha` | Método abrir detalhes. |
| `CarregarDetalhesAsync` | 31-90 | `int pid, DateTime inicio, List<GerenciadorTemperaturas.Core.Models.ProcessoLeitura> amostra, int versao` | Método carregar detalhes async. |
| `ValorOuIndisponivel` | 92-95 | `string valor` | Método valor ou indisponivel. |
| `BotaoDetalhe` | 97-110 | `string texto, bool habilitado, Action acao` | Método botao detalhe. |
| `CopiarTexto` | 112-115 | `string texto` | Método copiar texto. |
| `AdicionarLinhaDetalhe` | 117-141 | `string titulo, string valor` | Método adicionar linha detalhe. |
| `AdicionarTextoDetalhe` | 143-153 | `string texto` | Método adicionar texto detalhe. |
| `FecharDetalhes` | 155-160 | `` | Método fechar detalhes. |
| `BtnFecharDetalhes_Click` | 162-165 | `object sender, RoutedEventArgs e` | Método btn fechar detalhes click. |
| `AtualizarDetalhesSeAberto` | 167-177 | `` | Método atualizar detalhes se aberto. |

## `MainWindow.xaml.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `InicializarConfiguracoes` | 130-150 | `` | Método inicializar configuracoes. |
| `SelecionarItem` | 152-163 | `ComboBox combo, string texto` | Método selecionar item. |
| `TextoSelecionado` | 165-168 | `ComboBox combo` | Método texto selecionado. |
| `AplicarTema` | 170-225 | `` | Método aplicar tema. |
| `TemaDoSistemaEscuro` | 227-240 | `` | Método tema do sistema escuro. |
| `AplicarModoEscuroNaMoldura` | 242-257 | `bool escuro` | Método aplicar modo escuro na moldura. |
| `IrPara` | 259-284 | `Pagina pagina` | Método ir para. |
| `DefinirFundoNav` | 286-296 | `Button botao, bool selecionado` | Método definir fundo nav. |
| `EhBotaoSelecionado` | 298-301 | `Button botao` | Método eh botao selecionado. |
| `Nav_MouseEnter` | 303-313 | `object sender, MouseEventArgs e` | Método nav mouse enter. |
| `Nav_MouseLeave` | 315-321 | `object sender, MouseEventArgs e` | Método nav mouse leave. |
| `Nav_Click` | 323-329 | `object sender, RoutedEventArgs e` | Método nav click. |
| `BtnMenu_Click` | 331-339 | `object sender, RoutedEventArgs e` | Método btn menu click. |
| `TxtBuscar_TextChanged` | 341-346 | `object sender, TextChangedEventArgs e` | Método txt buscar text changed. |
| `BtnMinimizar_Click` | 348-351 | `object sender, RoutedEventArgs e` | Método btn minimizar click. |
| `BtnMaximizar_Click` | 353-356 | `object sender, RoutedEventArgs e` | Método btn maximizar click. |
| `AlternarMaximizar` | 358-361 | `` | Método alternar maximizar. |
| `AtualizarGlifoMaximizar` | 363-366 | `` | Método atualizar glifo maximizar. |
| `BtnFechar_Click` | 368-371 | `object sender, RoutedEventArgs e` | Método btn fechar click. |
| `Janela_MouseLeftButtonDown` | 373-388 | `object sender, MouseButtonEventArgs e` | Método janela mouse left button down. |
| `BtnExecutarNovaTarefa_Click` | 390-395 | `object sender, RoutedEventArgs e` | Método btn executar nova tarefa click. |

## `MainWindowDesempenho.Graficos.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `CriarCongelado` | 21-34 | `Color cor` | Método criar congelado. |
| `InscreverCorSerie` | 36-55 | `GraficoLinha grafico, string hex` | Método inscrever cor serie. |
| `RedesenharGraficosPerf` | 57-78 | `` | Método redesenhar graficos perf. |
| `AtualizarCabecalhoInfo` | 80-99 | `` | Método atualizar cabecalho info. |
| `AtualizarCpu` | 101-134 | `DesempenhoLeitura d, Brush texto` | Método atualizar cpu. |
| `AtualizarMemoria` | 136-155 | `DesempenhoLeitura d, Brush texto` | Método atualizar memoria. |
| `AtualizarGpu` | 157-205 | `DesempenhoLeitura d, Brush texto` | Método atualizar gpu. |
| `InscreverCor` | 207-225 | `GraficoLinha grafico, Color cor` | Método inscrever cor. |
| `AtualizarRede` | 227-250 | `DesempenhoLeitura d, Brush texto` | Método atualizar rede. |
| `ObterIpv4Principal` | 252-266 | `` | Método obter ipv 4 principal. |
| `AtualizarDisco` | 268-304 | `DesempenhoLeitura d, Brush texto` | Método atualizar disco. |
| `VelocidadeArquivo` | 306-312 | `double bytesPorSegundo` | Método velocidade arquivo. |
| `TemperatureTexto` | 314-317 | `double valor` | Método temperature texto. |
| `BrushTemperatura` | 319-325 | `double celsius` | Método brush temperatura. |

## `MainWindowDesempenho.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `InicializarDesempenho` | 58-64 | `` | Método inicializar desempenho. |
| `GarantirInfoSistema` | 65-70 | `` | Método garantir info sistema. |
| `InicializarInfoSistemaAsync` | 72-89 | `` | Método inicializar info sistema async. |
| `MontarCartoesDesempenho` | 91-119 | `` | Método montar cartoes desempenho. |
| `AdicionarCartao` | 121-182 | `string chave, string titulo, string discoChave = "", string redeNome = ""` | Método adicionar cartao. |
| `RecursoBrush` | 184-187 | `string chave` | Método recurso brush. |
| `EncurtarRede` | 189-196 | `string nome` | Método encurtar rede. |
| `SelecionarPaginaPerf` | 198-225 | `string chave` | Método selecionar pagina perf. |
| `AtualizarDesempenhoAsync` | 227-275 | `` | Método atualizar desempenho async. |
| `AplicarDesempenho` | 277-378 | `` | Método aplicar desempenho. |

## `MainWindowHistorico.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `CarregarHistoricoAsync` | 21-70 | `bool forcar` | Método carregar historico async. |
| `AplicarLeituraHistorico` | 72-80 | `HistoricoAplicativosLeitura leitura` | Método aplicar leitura historico. |
| `AplicarErroHistorico` | 82-90 | `string mensagem, bool generico` | Método aplicar erro historico. |
| `AplicarFiltroHistorico` | 92-178 | `` | Método aplicar filtro historico. |

## `MainWindowListas.Acoes.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `AplicarLinhas` | 21-63 | `` | Método aplicar linhas. |
| `EncontrarRolagem` | 65-85 | `DependencyObject raiz` | Método encontrar rolagem. |
| `AtualizarTotaisCabecalho` | 87-96 | `` | Método atualizar totais cabecalho. |
| `AtualizarSetas` | 98-117 | `` | Método atualizar setas. |
| `DefinirSeta` | 119-123 | `TextBlock elemento, bool ativa, bool decrescente` | Método definir seta. |
| `CabProc_Click` | 125-141 | `object sender, RoutedEventArgs e` | Método cab proc click. |
| `CabDet_Click` | 143-159 | `object sender, RoutedEventArgs e` | Método cab det click. |
| `AjustarPainelProcessos` | 161-164 | `` | Método ajustar painel processos. |
| `AjustarPainelDetalhes` | 166-169 | `` | Método ajustar painel detalhes. |
| `GrupoExpandir_Click` | 171-182 | `object sender, RoutedEventArgs e` | Método grupo expandir click. |
| `Lst_SelectionChanged` | 184-188 | `object sender, SelectionChangedEventArgs e` | Método lst selection changed. |
| `AtualizarBotoesAcao` | 190-196 | `` | Método atualizar botoes acao. |
| `ProcessoSelecionado` | 198-206 | `ListBox lista` | Método processo selecionado. |
| `Desembrulhar` | 208-216 | `object? item` | Método desembrulhar. |
| `LstProc_MouseDoubleClick` | 218-233 | `object sender, MouseButtonEventArgs e` | Método lst proc mouse double click. |
| `LstDet_MouseDoubleClick` | 235-241 | `object sender, MouseButtonEventArgs e` | Método lst det mouse double click. |
| `IrParaDetalhes` | 243-252 | `int pid` | Método ir para detalhes. |
| `ItemDoEvento` | 254-266 | `object fonte` | Método item do evento. |
| `BtnFinalizar_Click` | 268-280 | `object sender, RoutedEventArgs e` | Método btn finalizar click. |
| `FinalizarGrupo` | 282-296 | `GrupoLinha grupo` | Método finalizar grupo. |
| `FinalizarProcesso` | 298-317 | `ProcessoLinha item, bool arvore, bool perguntarSePrecisar` | Método finalizar processo. |
| `BtnEficiencia_Click` | 319-325 | `object sender, RoutedEventArgs e` | Método btn eficiencia click. |
| `AlternarEficiencia` | 327-343 | `ProcessoLinha linha` | Método alternar eficiencia. |
| `AbrirNovaTarefa` | 345-370 | `` | Método abrir nova tarefa. |
| `SelectTemplate` | 372-377 | `object item, DependencyObject container` | Método select template. |

## `MainWindowListas.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `InicializarListas` | 55-101 | `` | Método inicializar listas. |
| `AoMudarPagina` | 102-153 | `Pagina pagina` | Método ao mudar pagina. |
| `AtualizarAmostraAsync` | 154-178 | `` | Método atualizar amostra async. |
| `AtualizarListas` | 179-208 | `` | Método atualizar listas. |
| `ObterLinha` | 209-238 | `ProcessoLeitura leitura` | Método obter linha. |
| `ReconstruirProcessos` | 240-290 | `` | Método reconstruir processos. |
| `ObterGrupo` | 292-326 | `string chave, List<ProcessoLinha> filhos` | Método obter grupo. |
| `ReconstruirDetalhes` | 328-339 | `` | Método reconstruir detalhes. |
| `ComparadorValores` | 341-348 | `bool decrescente` | Método comparador valores. |
| `Comparar` | 350-357 | `object? a, object? b` | Método comparar. |
| `ValorLinhaProc` | 359-370 | `ProcessoLinha l, ColunaProc coluna` | Método valor linha proc. |
| `ValorGrupo` | 372-383 | `GrupoLinha g, ColunaProc coluna` | Método valor grupo. |
| `ValorLinhaDet` | 385-398 | `ProcessoLinha l, ColunaDet coluna` | Método valor linha det. |

## `MainWindowMenus.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `CriarItem` | 15-27 | `string cabecalho, Action acao, bool habilitado = true, bool marcavel = false, bool marcado = false` | Método criar item. |
| `Separador` | 29-32 | `` | Método separador. |
| `MenuContexto_Opening` | 34-78 | `object sender, RoutedEventArgs e` | Método menu contexto opening. |
| `MontarMenuGrupo` | 80-104 | `ContextMenu menu, GrupoLinha grupo` | Método montar menu grupo. |
| `MontarMenuProcesso` | 106-153 | `ContextMenu menu, ProcessoLinha linha` | Método montar menu processo. |
| `MontarMenuDetalhes` | 155-214 | `ContextMenu menu, ProcessoLinha linha` | Método montar menu detalhes. |
| `SelecionarColunasProcessos` | 216-231 | `` | Método selecionar colunas processos. |
| `Depurar` | 233-243 | `ProcessoLinha linha` | Método depurar. |
| `CriarDespejo` | 245-257 | `ProcessoLinha linha` | Método criar despejo. |

## `MainWindowPaginas.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `InicializarPaginas` | 23-41 | `` | Método inicializar paginas. |
| `AtualizarPaginaAsync` | 43-71 | `Pagina pagina` | Método atualizar pagina async. |
| `PreencherInicio` | 73-100 | `List<ItemInicializacao> itens` | Método preencher inicio. |
| `PreencherServicos` | 102-127 | `List<ItemServico> itens` | Método preencher servicos. |
| `PreencherUsuarios` | 129-167 | `List<SessaoUsuario> sessoes` | Método preencher usuarios. |
| `AtualizarBotoesPagina` | 170-185 | `` | Método atualizar botoes pagina. |
| `AlternarSelecionadoInicio` | 187-206 | `` | Método alternar selecionado inicio. |
| `BtnPropriedadesInicio_Click` | 208-214 | `object sender, RoutedEventArgs e` | Método btn propriedades inicio click. |
| `LstPaginas_SelectionChanged` | 216-219 | `object sender, SelectionChangedEventArgs e` | Método lst paginas selection changed. |
| `LstInicio_MouseDoubleClick` | 221-231 | `object sender, System.Windows.Input.MouseButtonEventArgs e` | Método lst inicio mouse double click. |
| `ControlarServicoSelecionado` | 233-245 | `string acao` | Método controlar servico selecionado. |
| `BtnAbrirServicos_Click` | 247-250 | `object sender, RoutedEventArgs e` | Método btn abrir servicos click. |
| `BtnGerenciarUsuarios_Click` | 252-255 | `object sender, RoutedEventArgs e` | Método btn gerenciar usuarios click. |
| `BtnDesconectar_Click` | 257-273 | `object sender, RoutedEventArgs e` | Método btn desconectar click. |
| `BtnFazerLogoff_Click` | 275-295 | `object sender, RoutedEventArgs e` | Método btn fazer logoff click. |

## `MainWindowTemperaturas.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `InicializarTemperaturas` | 19-22 | `` | Método inicializar temperaturas. |
| `AtualizarTemperaturas` | 24-73 | `SensoresLeitura? s` | Método atualizar temperaturas. |
| `VerificarPromptPawnIo` | 75-87 | `SensoresLeitura s` | Método verificar prompt pawn io. |
| `BtnInstalarPawnIo_Click` | 89-92 | `object sender, RoutedEventArgs e` | Método btn instalar pawn io click. |
| `InstalarPawnIoAsync` | 94-121 | `` | Método instalar pawn io async. |
| `Achar` | 123-126 | `List<LeituraSensor> lista, Func<LeituraSensor, bool> filtro` | Método achar. |
| `SincronizarSensores` | 128-142 | `CartaoTemperatura card, List<SensorLinha> desejados` | Método sincronizar sensores. |
| `AtualizarCartaoCpu` | 144-185 | `SensoresLeitura s, System.Globalization.CultureInfo pt` | Método atualizar cartao cpu. |
| `AtualizarCartaoGpu` | 187-227 | `SensoresLeitura s, System.Globalization.CultureInfo pt` | Método atualizar cartao gpu. |
| `NomeAmigavelGpu` | 229-234 | `string nome` | Método nome amigavel gpu. |
| `AtualizarCartaoPlaca` | 236-279 | `SensoresLeitura s, System.Globalization.CultureInfo pt` | Método atualizar cartao placa. |
| `AtualizarCartaoArmazenamento` | 281-314 | `SensoresLeitura s, System.Globalization.CultureInfo pt` | Método atualizar cartao armazenamento. |
| `Congelar` | 316-325 | `Color cor` | Método congelar. |
| `CorTemperaturaTexto` | 327-331 | `double valor` | Método cor temperatura texto. |
