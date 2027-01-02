# Histórico de sessões de desenvolvimento

Acrescente as entradas ao final, em ordem cronológica. Registre só o que ajuda a próxima sessão: pedido, mudança, decisão, verificação com resultado, pendência e lição. Não copie logs inteiros, credenciais ou dados pessoais. O protocolo completo está em `SKILL.md`.

### 2027-01-02: Página Desempenho no estilo do Gerenciador de Tarefas (0.22.0)

- **Pedido:** refazer a página Desempenho seguindo a organização do Gerenciador de Tarefas do Windows 11; melhorar o acabamento visual em Slint; testar, documentar e publicar a versão 0.22.0.
- **O que mudou:** novos dados de uso por processador lógico, motores de GPU agrupados, composição de memória e séries de 60 s por recurso; nova interface em `gt-app/ui/desempenho_*.slint` e modelos divididos; cartões laterais, gráfico principal com área, estatísticas, painel por recurso, grade de lógicos, composição de memória e rolagem do detalhe. Textos novos nos quatro idiomas. Versão 0.22.0 e documentos atualizados.
- **Decisões e porquês:**
  - A leitura nova entra na amostra existente; nenhum temporizador ou trabalhador novo foi criado para a página.
  - O uso total da GPU é o motor mais ocupado, não a soma dos motores; a soma de cada motor fica limitada a 100%. O `nvidia-smi` também cobre a primeira amostra quando o PDH devolve zero.
  - A composição da memória só é desenhada quando as quatro partes fecham com o total; em uso = total menos disponível menos modificada.
  - Disco tem chave `disco:<indice>`, não letra de unidade; a letra pode mudar sem perder histórico.
  - Lacuna quebra o gráfico e zero é valor válido; cache de CPU sem leitura vira traço.
  - A barra de composição e as cores de gráfico têm tokens próprios; no alto contraste, memória e recepção de rede usam cores diferentes.
  - Ajustes de revisão: setas na página 1 trocam o recurso; rótulo DirectX corrigido; coluna de estatísticas com 300 px para caber o chinês; limiar lado a lado em 590 px.
  - A ação padrão de acessibilidade (`accessible-action-default`) não foi implementada; segue como lacuna conhecida do app.
- **Verificação:** suíte completa no Windows com `TEST_EXIT=0`: 111 testes de `gt-core`, 110 de `gt-app`, 193 de `gt-platform`, 5 de integração de desempenho e 1 de versão (420). Sonda `desempenho` leu 12 processadores lógicos, 9 motores e composição fechando com o total. As capturas cobriram pt, en, es e zh, temas claro e escuro e várias larguras, mas não todas as combinações; clique no cartão Memória e rolagem por roda funcionaram. Medição da página visível: mediana de 0,94% de um núcleo, 53,5 MB de trabalho e 27,3 MB privada. Privacidade: 0 achados. Release `v0.22.0` publicada no commit `c5038164ec7d27cbbaf1dafac400135a5815f366`; os três assets foram baixados pela URL pública e os tamanhos e hashes bateram.
- **Pendências:** não houve comparação lado a lado com o Gerenciador de Tarefas; a tentativa de abrir/capturar o `taskmgr` falhou. A medição com a janela minimizada não foi válida. A página não foi vista em máquina sem GPU NVIDIA nem repetida no i5-9400F. O certificado de assinatura continua pendente.
- **Lições:** a resposta final afirmou que as setas e todas as combinações de idioma, tema e largura tinham sido observadas, mas não tinham; o mantenedor marcou a entrega como incorreta. Registrar só o que foi visto. O mantenedor também cobrou atualização contínua da linha do tempo e mais acabamento visual antes de encerrar.

### 2027-01-02: Criação da skill `/taskmanager-temps`

- **Pedido:** criar uma skill chamada `/taskmanager-temps` com tudo o que um agente deve saber sobre as escolhas de desenvolvimento do app e sobre o código, e que também seja atualizada a cada invocação com informações pertinentes da sessão.
- **O que mudou:** criados `.dsh/skills/taskmanager-temps/SKILL.md`, `referencias/codigo-e-decisoes.md`, `referencias/ambiente-e-release.md` e este histórico. A skill fica na raiz do repositório, no diretório de projeto que o DSH carrega como prioridade máxima.
- **Decisões e porquês:**
  - `SKILL.md` é o índice e o contrato de trabalho; as referências guardam o mapa do código, as decisões de dados e interface e o passo a passo de ambiente, testes, release e publicação.
  - O protocolo de atualização manda registrar a sessão no histórico e promover fatos duráveis antes da resposta final, sempre que houver informação pertinente. Sessão sem fato novo não inventa entrada.
  - A skill não guarda token, IP, nome de usuário do Windows nem credencial. Os caminhos do Windows usam `%USERPROFILE%`; o auxiliar do C# foi diferenciado do auxiliar do Rust.
  - O teste de linha de base, com agente sem a skill, mostrou que publicação manual, zip de licenças, helpers do Windows e critério de pronto não estavam no repositório; esses pontos entraram nas referências. Um segundo agente, já usando a skill, reconstruiu o checklist de versão e release e apontou três ajustes e um caminho errado no exemplo do zip, todos corrigidos.
- **Verificação:** a ferramenta de skill carregou `taskmanager-temps` e o catálogo da sessão passou a listar o nome. O agente de validação confirmou a referência da seção da página Desempenho e os demais ajustes foram conferidos no arquivo; a varredura de privacidade saiu com código 0 e zero achados; o `git diff --check` saiu limpo.
- **Pendências:** a skill diz que a página Desempenho tem capturas e setas parcialmente observadas; isso continua registrado como limite da 0.22.0. Não há verificação automática de que uma sessão futura cumpriu a atualização da skill; isso depende do agente seguir o protocolo.
- **Lições:** descrição de skill com dois-pontos em português precisa ficar entre aspas no frontmatter YAML, senão a skill não carrega; o teste com agente novo ajuda a achar esses furos. Registrar no histórico só o que foi feito e verificado.
