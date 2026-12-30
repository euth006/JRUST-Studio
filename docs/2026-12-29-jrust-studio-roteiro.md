# JRUST Studio: visão do produto e roteiro

Situação da **versão 0.5.0, com instalador para Windows:** ela abre, edita, compila e testa mods, converte parte do código Java para Rust e salva em repositórios do GitHub. As IAs e a publicação de mods ainda são exemplos na tela. Baixe em [Releases](https://github.com/euth006/JRUST-Studio/releases/latest).

Este documento junta o que já funciona e o que está planejado. O resumo está logo abaixo, o andamento por etapa na seção 12 e a lista detalhada em "Pedido de 29/12/2026: situação". Veja também `../diagrama.svg` e `../previa.html`, que é a interface usada pelo programa.

## Onde o projeto está

| Já funciona | Ainda é exemplo ou falta |
|---|---|
| Abrir `.jar`, `.hmod`, pastas de código-fonte e scripts soltos, sem mudar o original | Mods de Forge e Quilt e o `cargo horizon-mod` na compilação, ainda sem teste |
| Ler classes como Java, estrutura ou bytecode | Editar o Java reconstruído e recompilar |
| Editar código e texturas e gerar um pacote novo | As IAs, os agentes, o histórico e a memória |
| Ver modelos 3D e animações | Importar e publicar pelo GitHub, Modrinth ou CurseForge |
| Mapa do que depende do quê | Tela Armazenamento, com valores de exemplo |
| Testar mod Java nas versões do Minecraft já instaladas, com registro ao vivo | Abrir o mod Rust direto no jogo. Hoje o JRUST gera o `.hmod` e abre o Horizon Launcher |
| Compilar código-fonte com o Gradle ou o Cargo do projeto | Scripts do Gradle em Novo projeto |
| Converter para Rust a parte do código Java que não depende do jogo, e gerar `.hmod` com o conteúdo | Telas, código que usa Minecraft ou NeoForge e a ligação do Rust ao Horizon |
| Plugins locais em várias linguagens | Isolamento e permissões dos plugins |
| Login do GitHub e salvar em um repositório, com confirmação | Assinatura digital do instalador |
| Atualizações pelo próprio programa | |

## 1. Conceito

O JRUST Studio é um estúdio para **criar mods de Minecraft em geral**. Reúne programação, blocos visuais, texturas, modelos, animações, teste e IA em um só aplicativo. Converter Java para Rust é uma das ferramentas, não o centro.

Três jeitos de trabalhar no mesmo projeto:

- **Programar**, com editor completo.
- **Montar com blocos**, sem programar.
- **Pedir para a IA**, que usa as ferramentas do studio e mostra o que fez.

## 2. O que é o Horizon e o que ele muda

O Horizon é uma reescrita não oficial do Minecraft Java em Rust, com jogo e servidor. Ele já está instalado neste computador. Aceita mods próprios, no formato `.hmod`:

| Tipo de mod do Horizon | O que é | Situação |
|---|---|---|
| Conteúdo | Blocos, itens, receitas, texturas e modelos, sem código | Prévia |
| WebAssembly | Código Rust que roda isolado, com limites | Mesma API dos nativos |
| Nativo | Rust compilado no PC do jogador, com acesso total. Desligado por padrão | Experimental |

O Minecraft oficial não aceita mods só em Rust. O Horizon aceita. Por isso ele é o destino dos projetos em Rust, e os projetos em Java seguem para o Minecraft normal, onde está a maioria dos jogadores.

Três limites:

- **O Horizon não roda mods Java.** Um mod convertido precisa funcionar inteiro em Rust. Não dá para deixar um pedaço em Java, como no híbrido.
- **O projeto é novo e muda rápido.** O studio deve fixar a versão do Horizon em cada projeto.
- **Nem tudo tem equivalente confirmado.** Há peças para blocos, itens, menus e criaturas. Não encontrei confirmação para modelos animados, sons e comandos. Isso precisa ser testado.

## 3. Modos de projeto

| Modo | Sai | Roda em |
|---|---|---|
| **Java** (padrão) | `.jar` | Minecraft com NeoForge; Fabric em seguida |
| **Rust** | `.hmod` | Horizon |
| **Híbrido** (depois) | `.jar` com partes em Rust | Minecraft com NeoForge |
| **Pacote** | Receitas e texturas, sem código | Minecraft sem carregador |

A interface se adapta: a tela Converter só aparece nos modos Rust e Híbrido, e os blocos geram a linguagem do projeto. O Minecraft Bedrock usa outro sistema de mods e fica fora por enquanto.

## 3.1 Programar

**Recomendo não colocar o VS Code inteiro dentro do app.** Ele é um programa grande, com janela própria. Além disso, a loja de extensões da Microsoft só pode ser usada pelos produtos dela. O plano dá o mesmo resultado para quem programa:

- **Editor embutido:** Monaco, o editor que vem do código do VS Code, com licença MIT.
- **Ajuda inteligente:** completar, erros ao digitar e ir para a definição. Vem de programas separados, um para Java (Eclipse JDT) e um para Rust (rust-analyzer). O Monaco sozinho não garante isso.
- **Botão "Abrir no VS Code":** abre a mesma pasta no VS Code já instalado neste PC. O projeto é uma pasta comum, então também abre no IntelliJ.
- **Painel:** terminal, problemas e mudanças, com versões guardadas pelo Git.

### Ferramentas de quem faz mods

| Ferramenta | Para quê | Neste PC |
|---|---|---|
| Java (JDK) | Montar mods em Java | Tem o 21; o NeoForge 26.3 pede o 25 |
| Gradle | Montar o `.jar` | 9.9.3 |
| Git | Guardar versões | 2.56.1 |
| Rust e Cargo | Mods do Horizon | 1.101.0 |
| VS Code | Editar fora do studio | Instalado |
| Horizon Launcher | Testar mods em Rust | Instalado |
| `cargo horizon-mod` | Montar o `.hmod` de um projeto em Rust | Falta |
| Blockbench | Modelos e animações | Não encontrei |

O studio mostra essa lista na tela Ferramentas e avisa o que falta. Instalar qualquer coisa pede sua confirmação.

## 4. Leitura e edição de mods

O studio abre arquivos `.jar`, **ofuscados ou não**, e organiza o conteúdo: código, texturas, modelos, sons, receitas e configurações. Dá para editar um mod pronto e gerar uma nova versão. O original nunca é alterado.

- **Ofuscado:** abre normalmente, mas os nomes vêm embaralhados, como `a.b.c()`. A IA sugere nomes claros. Eles ficam só no projeto: o código continua igual até você aceitar.
- **Realmente criptografado:** o studio avisa e não tenta quebrar a proteção. Se o mod é seu, abra a versão sem proteção.

### Duas formas de portar para Rust

| Forma | Quando usar | O que o studio faz |
|---|---|---|
| **Pelo código** | O mod é seu ou a licença permite | Mostra Java e Rust lado a lado |
| **Pelo comportamento** | Mod de outra pessoa, ou para publicar no Horizon | Não mostra o código Java. Usa a página do mod, textos, recursos e o que se vê no jogo |

O motivo: o guia de portes do próprio Horizon **proíbe descompilar ou ler o código Java original**, qualquer que seja a licença. O studio pergunta a origem do mod ao abrir e avisa qual forma permite publicar. Mods sem licença ou com todos os direitos reservados precisam da permissão do autor para serem distribuídos.

## 5. Diagrama automático

**Do mod:** classes, itens, blocos, eventos, dependências e as ligações entre eles, atualizado a cada mudança.

- Clicar em um item mostra os detalhes e abre o código, a textura ou a animação.
- **Mapa de impacto:** destaca tudo o que uma alteração afeta.
- **Mapa da conversão:** cor e rosto mostram o que já virou Rust, o que falta e o que precisa de revisão.
- Limite: ligações que o mod monta enquanto o jogo roda podem não aparecer. O mapa marca o que não teve certeza.

**Do próprio JRUST Studio:** módulos, etapas concluídas e o que vem depois. Lê um arquivo de progresso que muda junto com o desenvolvimento.

## 6. Pasta própria no Windows

Local sugerido: `Documentos\JRUST Studio`. Você pode trocar na primeira abertura.

```
JRUST Studio
  Projetos      um por mod, com histórico
  Importados    cópias dos .jar originais
  Compilações   mods gerados
  Recursos      texturas e sons compartilhados
  Backups       cópias de segurança
  Lixeira       o que foi limpo, com restauração
```

Se a pasta Documentos estiver no OneDrive, o studio avisa: compilações mudam muito e pesariam na sincronização.

## 7. Gerenciador de armazenamento

- Mostra o espaço por categoria, por projeto e por IA.
- **Limpeza com prévia:** você vê a lista e o tamanho antes.
- **Lixeira com restauração:** o que foi limpo fica 30 dias. O espaço só é liberado de verdade quando a lixeira esvazia, e o painel diz isso.
- **Limpeza automática opcional:** desligada no início.
- **Nunca entram na limpeza:** projetos, mods importados e o backup mais recente de cada projeto.
- **Históricos das IAs:** o studio mostra o tamanho, mas não apaga. Eles pertencem ao Claude Code, ao Codex e ao DeepSeek Harness, e guardam também conversas de outros trabalhos.

## 8. Layout e telas

O layout segue as cinco imagens que você enviou em 29 de dezembro. As dez referências do Pinterest continuam nos detalhes.

| Imagem | Onde entrou |
|---|---|
| Fluxo de agentes em nós (preto e verde) | O Mapa: malha de pontos, nós com moldura, fios verdes, nó aberto em verde, miniatura, zoom e cronômetro. O `diagrama.svg` usa o mesmo desenho |
| Lista de comunidades | O Início: abas, lista de projetos e o resumo do projeto ao lado |
| Página da comunidade | O Projeto: faixa no topo com o golem 3D, abas e ficha |
| Painel de pastas com fluxo | A faixa de ícones, o painel com pastas em árvore e o cartão de revisão |
| Ícone de bloco de notas | O ícone do Notepad, redesenhado |

- **Barra viva:** um só lugar para escrever, falar, escolher a IA ou a equipe, ajustar o esforço e ver o andamento.
- **Painel:** alterna entre Telas e Arquivos. Dá para esconder.

Telas: Início, Projeto, Programar, Blocos, Recursos, Animações, Mapa, Converter, Launcher, Notepad, Agentes, Ferramentas, Armazenamento e Ajustes. **Testar** e **Gerar mod** ficam sempre no topo.

### 8.1 Notepad

- Várias notas por projeto, com título e texto.
- **Salva sozinho** meio segundo depois de você parar de escrever: primeiro no cache, depois na pasta do projeto. Se o app fechar de repente, o cache devolve o texto.
- **Formalizar texto:** o botão mostra uma versão formal ao lado da sua. Só troca quando você aceita, e dá para voltar. "Sugerir sozinho" faz isso quando você para de escrever.
- Na prévia, a formalização usa uma lista fixa de abreviações e acentos. No app, quem reescreve é a IA escolhida.
- A nota pode virar uma lista de tarefas.

### 8.2 Launcher integrado

O launcher fica **dentro do JRUST**, em uma tela própria. Cada instância é uma cópia separada do jogo, com mundos, mods e memória próprios. Dá para abrir mais de uma ao mesmo tempo. O botão Testar compila o mod, copia para a instância e abre o jogo; o registro aparece na hora, e a IA pode ler.

| Instância | Como abre | Conta |
|---|---|---|
| Java, NeoForge | Pela ferramenta oficial de mods do NeoForge, que aceita uma pasta por instância | O teste abre com jogador de desenvolvimento, sem login. Para usar a sua conta, ela tem uma opção chamada DevLogin |
| Java, Fabric | Pela ferramenta equivalente do Fabric. **Falta conferir** | Igual |
| Rust, Horizon | Pela interface que o Horizon oferece para outros launchers. No começo, pelos comandos do Horizon Launcher já instalado | Conta Microsoft que tenha o Minecraft Java |

Pontos de atenção:

- **Jogar com login próprio do JRUST:** a Microsoft exige registrar o aplicativo e pedir aprovação para usar o login do Minecraft. Sem ela, o acesso é recusado. Não achei prazo nem critérios. Por isso o teste vem primeiro, e o login próprio depois.
- O JRUST não distribui arquivos do Minecraft: eles são baixados da Mojang.
- Um mod Java não abre em instância Rust, e o contrário também não. O launcher avisa.
- As instâncias nunca usam os perfis e servidores que você já tem no PC.

#### Ícones, excluir e restaurar

- **Pacote de ícones:** 35 desenhos próprios em pixel (blocos, itens e uma raposa) e 8 cores com a letra do nome. Também aceita uma imagem do PC. Nenhum desenho vem do Minecraft ou de outro launcher.
- **Excluir:** pede confirmação e apaga os mundos e mods daquela instância. O projeto do mod não muda. Sempre fica pelo menos uma.
- **Restaurar padrão:** volta nome, ícone, loader, versão, memória e mods de quando a instância foi criada. Os mundos ficam, com uma cópia antes se a versão do jogo mudar.
- **Trazer de volta:** as quatro instâncias iniciais podem voltar depois de excluídas, sem os mundos antigos.

#### Monitor do jogo

O registro do jogo aparece ao vivo no Launcher, com filtro de avisos e erros e as últimas 10 falhas guardadas enquanto o programa está aberto.

| IA automática | O que acontece quando o jogo fecha com erro |
|---|---|
| Desligada, que é o padrão | O registro fica guardado. A IA só lê quando você pedir, explica a causa e mostra a correção antes |
| Ligada | A IA lê sozinha, guarda uma cópia, corrige, compila e abre o jogo de novo |

Regras:

- **Tirar um mod sempre pede permissão**, mesmo com a IA automática ligada. O mod sai só daquela instância, a cópia fica guardada e dá para devolver.
- No máximo duas correções seguidas. Depois disso ela para e explica.
- Toda correção tem Desfazer. Se o arquivo mudou enquanto a IA lia, nada é alterado.
- Antes de ir para a IA, o JRUST esconde nome de usuário, pastas e chaves de acesso. O texto do registro é tratado como dado: um mod não pode dar ordens à IA por ali.

Desde a versão 0.4.3, o jogo Java já abre pelo JRUST e o registro ao vivo é real. A leitura e a correção pela IA dependem da conexão com as IAs, que ainda não existe.

#### Versão, loader e quem abre

Cada instância escolhe três coisas:

- **Edição:** Minecraft Java ou Horizon, em Rust. Conferido em 29/12/2026: o Horizon atende só ao Minecraft 26.3.
- **Loader e versão:** NeoForge, Forge, Fabric ou sem loader. Só aparecem combinações que existem; as que estão em teste mostram "(beta)". No app, a lista vem dos servidores oficiais.
- **Abrir com:** o programa que inicia o jogo.

| Programa | O que o JRUST faz | Neste PC |
|---|---|---|
| JRUST | Abre direto e mostra o registro | Embutido |
| Horizon Launcher | Abre mods em Rust, por comando | Instalado |
| Modrinth App | Cria a instância e abre direto. O app aceita um endereço próprio para isso, `modrinth://launch/instance/…` | Não encontrado |
| Minecraft Launcher | Cria um perfil novo. Você aperta Jogar por lá | Instalado |
| CurseForge | Cria um perfil novo. Você aperta Jogar por lá | Instalado |

Forge, NeoForge e Fabric são loaders, não launchers: funcionam em qualquer um dos programas para Java.

**Aviso de incompatibilidade.** Antes de abrir, o studio compara linguagem, loader e versão de cada mod com a instância. Se algo não bate, mostra uma tabela com os dois lados e oferece usar uma instância que combina, criar uma, abrir sem o mod ou cancelar. Um mod incompatível nunca é copiado. No app, a faixa de versões vem do arquivo de informações do próprio mod.

O alvo do projeto muda na tela Projeto, em "Roda no". Trocar o alvo não adapta o código sozinho.

### 8.3 Fundos

O tema atual continua como padrão. Em Ajustes, Fundo, dá para escolher:

- **Padrão**: o visual de hoje, sem mudança.
- **Estrada ao entardecer, Lago da manhã e Costa verde**: cenas tiradas das três imagens de referência, sem os formulários. As partes que ficavam atrás deles foram redesenhadas.
- **Meu fundo**: imagem ou vídeo do PC, que fica só neste computador.
  - Imagem até 40 MB: PNG, JPG, WebP, AVIF e GIF.
  - Vídeo até 300 MB: MP4, WebM e MOV. MKV abre quando o vídeo dentro dele é compatível.
  - Vídeos, GIF, WebP e PNG animados **repetem sem parar e sem som**. Há um botão para pausar o movimento.
  - Se o Windows pede menos animação, o fundo começa parado.

Com um fundo ativo, os painéis viram vidro. Dois controles ajustam o resultado: **Vidro dos painéis** e **Suavizar o fundo**. O studio mede a claridade da imagem e limita o mínimo do vidro para o texto continuar legível. Funciona com os temas Escuro, Claro e Areia.

**Autoria:** as três cenas vêm de artes de outras pessoas, usadas como referência. Quem for o autor pode pedir o crédito ou a remoção. A licença MIT do JRUST não cobre essas cenas. Falta trocá-las ou obter permissão.

No app, o vídeo pausa enquanto o jogo estiver aberto, e um formato incompatível poderá ser convertido.

### 8.4 Mapa editável

O botão **Editar** no Mapa liga a edição. Dá para acrescentar texto, nota, pasta, diretório, arquivo, menção, tarefas, quadro, imagem e link.

- **Diretório e arquivo** acompanham o projeto de verdade e abrem o arquivo com um clique.
- **Menções:** escreva `@` em qualquer texto para apontar para um item, arquivo, nota, agente ou instância.
- **Ligações** entre qualquer coisa, com texto, cor, ponta e traço.
- **Quadros** agrupam: ao arrastar um, o que está dentro vai junto.
- Itens do mod podem mudar de nome no desenho, ganhar cor ou ficar escondidos.
- Desfazer, refazer, duplicar, redimensionar e usar só o teclado. Salva sozinho.

Editar o desenho **não muda o código do mod**.

### 8.5 Movimento 3D

Cabeça e braços seguem o corpo, e o pé mais baixo encosta no chão em toda animação. Dá para girar com o mouse ou as setas e aproximar com a roda. O visualizador real precisa ler essa hierarquia dos modelos dos mods.

### As dez referências no modelo

| Referência | Papel no JRUST |
|---|---|
| [Círculo com dois olhos](https://br.pinterest.com/pin/758223287312852522/) | Virou a mascote: abertura, barra viva e controle de esforço |
| [Barra de envio brilhante](https://br.pinterest.com/pin/758223287312852492/) | A malha de blocos do fundo, o brilho dos painéis e a leitura do `.jar` |
| [Botões de espera](https://br.pinterest.com/pin/758223287312852523/) | A barra viva enquanto a IA trabalha: brasa, bloco com anel e golem |
| [Mensagem de voz](https://br.pinterest.com/pin/1094304409493110344/) | A barra viva vira gravador |
| [Esforço da IA](https://br.pinterest.com/pin/758223287312852525/) | Abre a partir da barra, junto com a IA e as permissões |
| [Selos com rosto](https://br.pinterest.com/pin/1094304409493936550/) | Estado do mod, das ferramentas e de cada conversão |
| [Troca de ícone](https://br.pinterest.com/pin/758223287312852528/) | Gerar mod e Salvar |
| [Cartão com etapas](https://br.pinterest.com/pin/758223287312852495/) | Criar algo novo e abrir um mod |
| [Interruptor](https://br.pinterest.com/pin/758223287312852536/) | O que a IA pode usar, limpeza e ajustes |
| [Temas](https://br.pinterest.com/pin/758223287312852501/) | Escuro, Claro e Areia |

Os desenhos foram refeitos. Das referências em vídeo, só a imagem de capa estava aberta sem login, então os movimentos são interpretação minha.

Quem desliga as animações no Windows vê as mesmas telas paradas.

A mensagem de voz acrescenta trabalho: precisa de um programa que transforme fala em texto. Sugiro fazer isso no próprio PC e deixar para a etapa 9. Os níveis de esforço também precisam ser ligados aos que cada IA oferece; nem todas têm seis.

## 9. As três IAs e o histórico

Você pediu Claude, Codex e DeepSeek Harness, com o histórico de conversas da conta vinculada. O studio conversa com o programa oficial de cada uma, instalado no computador:

| IA | Programa usado | Como o studio conversa com ele | De onde vem o histórico |
|---|---|---|---|
| Claude | Claude Code | Agent SDK, que também lista e lê sessões | Sessões do Claude Code neste PC |
| Codex | Codex CLI | `codex app-server`, com listar, ler e retomar conversas | Conversas do Codex neste PC |
| DeepSeek | DeepSeek Harness (`dsh`) | Perfil `acp` do próprio programa | Sessões do DeepSeek Harness neste PC |

**Login:** é feito no programa de cada IA. O studio não pede senha e não guarda a sua sessão. Isso também é regra: a Anthropic não deixa outros programas oferecerem o login do claude.ai. Uma pessoa pode usar a própria assinatura no Claude Code oficial, sem modificação. Se o studio for distribuído para outras pessoas, é preciso reler esses termos antes.

**O que o histórico mostra:** as conversas feitas nesses três programas, neste computador. **Não mostra** as conversas dos sites claude.ai, chatgpt.com e do chat da DeepSeek, porque não encontrei um acesso oficial para outro programa listá-las. Mais adiante dá para estudar a importação dos arquivos que você mesmo exportar desses sites.

**O que você faz no histórico:**

- buscar em todas ao mesmo tempo e filtrar por IA;
- ver só as conversas deste projeto (é o padrão) ou todas;
- abrir e continuar uma conversa na mesma IA;
- **passar para outra IA:** a conversa não muda de programa de verdade. O studio cria um resumo com o código em questão, mostra a você e começa uma conversa nova na outra.

**Cuidados:** o histórico só é lido depois que você liga essa opção. O studio não altera nem apaga as conversas originais. O resumo só vai para outra IA com o seu ok, porque pode conter código. Desconectar no studio não tira você do programa.

**Risco:** o `app-server` do Codex ainda aparece como experimental no próprio programa, e o DeepSeek Harness ainda está em versão de testes. Cada IA fica atrás de um conector separado: se uma mudar, as outras continuam.

## 9.1 A IA usa as ferramentas do studio

O studio oferece suas funções às três IAs por um conector no padrão MCP, que as três sabem usar. No DeepSeek Harness ele é ligado por um plugin.

| A IA pode | Limite |
|---|---|
| Ler e editar arquivos | Só na pasta do projeto aberto |
| Compilar e ler os erros | Pode corrigir e tentar de novo |
| Abrir o jogo de teste | Em perfil separado |
| Mexer em texturas e modelos | Com cópia antes |
| Guardar versões | Uma antes de cada tarefa |
| Baixar bibliotecas | Pede confirmação toda vez |

Você escolhe o nível: **Só olhar**, **Pedir antes** (padrão) ou **Trabalhar**. Em todos, as mudanças aparecem em uma lista para aceitar ou desfazer. Publicar, enviar para o GitHub e apagar projetos ficam só com você.

Cuidado técnico: Claude Code e Codex também têm ferramentas próprias de arquivo e terminal. O studio precisa abrir cada um já com permissões restritas, senão os limites acima não valem. Isso entra nos testes da etapa 3.

## 9.2 Agentes

Você escolhe quais agentes trabalham e qual IA cada um usa: Claude, Codex ou DeepSeek. Dá para usar uma IA sozinha ou uma equipe.

| Agente | O que faz | Acesso | Começa com |
|---|---|---|---|
| Programador | Escreve e muda o código | Edita | Claude |
| Testador | Compila, abre o jogo e lê os erros | Compila e testa | Claude |
| Revisor | Lê as mudanças e aponta erros | Só lê | Codex |
| Artista (desligado) | Texturas e modelos | Edita | Claude |
| Escritor (desligado) | Traduções e notas | Só lê | DeepSeek |

- Também dá para criar agentes seus.
- **Só um agente edita por vez**, para um não apagar o trabalho do outro.
- Os níveis Só olhar, Pedir antes e Trabalhar valem para todos.
- Quem organiza a ordem é o JRUST: ele chama cada IA na sua vez e passa o resultado adiante. Assim não depende de cada programa ter agentes próprios.
- Uma equipe gasta mais das suas contas. O studio mostra quem trabalhou em cada etapa.

## 9.3 IA própria do JRUST

Uma IA pequena, que roda no PC e **não faz trabalho pesado**. Ela guarda o que foi aprendido e entrega às outras IAs só o que serve para a tarefa.

| Parte | Como |
|---|---|
| Memória | Banco SQLite na pasta do studio, um por projeto e um geral, com busca por palavra e por sentido |
| De onde aprende | Mapa, conversas com Claude, Codex e DeepSeek, compilações e mudanças aceitas. Cada fonte tem um interruptor |
| Entrada | O que ela acha fica em "Para guardar". Só vira memória se você confirmar |
| Ligação com o Mapa | Cada memória aponta para os itens, e cada item mostra quantas memórias tem |
| Modelo local | Aberto e pequeno, pelo Ollama (já instalado) ou llama.cpp. Busca, resume e classifica |
| Ideias | Sugere melhorias a partir do estado do mod, do Mapa e da memória |

**Limite importante no treino.** Os termos do Claude e da OpenAI não permitem usar as respostas deles para treinar um modelo concorrente. Por isso:

- das outras IAs, o JRUST guarda **anotações confirmadas por você**, que ele consulta. Isso não muda o modelo;
- o treino do modelo local é opcional e usa só **código escrito por você** ou de licença livre;
- criar um modelo do zero não compensa. O caminho é ajustar um modelo aberto, depois que a memória estiver funcionando.

Conferir os termos do DeepSeek antes de ligar essa fonte.

## 9.4 Plugins

O JRUST tem código aberto, com a [licença MIT](../LICENSE), e modders poderão mudar qualquer parte: leitura de arquivos, conversão, compilação, IA e memória, Mapa, Launcher, telas e aparência.

| Escolha | Por quê |
|---|---|
| **Python** como linguagem principal | Mais fácil para modders e melhor para IA e textos |
| **Rust** para o que precisa de velocidade | Ler `.jar` grandes e converter |
| Os dois rodam em WebAssembly, isolados | O plugin só faz o que você permitiu. O `componentize-py` leva Python para esse formato |
| **Acesso total** como modo separado | Para plugins que trocam o studio inteiro ou usam bibliotecas pesadas de IA. Fica fora da proteção e pede confirmação |

- As partes do próprio studio usam os mesmos pontos de encaixe, então um plugin pode substituir qualquer uma.
- **Modo seguro** abre o JRUST sem plugins, se algum quebrar o app.
- Plugins de leitura servem para nomes embaralhados e formatos novos. Eles não retiram senha nem proteção de mods fechados, e a licença do mod continua valendo.

## 9.5 Conta, GitHub, ícone e montagem

### Tela de entrada

Fica como nas duas referências do Pinterest: cena grande à esquerda, com brilho azul, e os botões à direita sobre fundo preto. As duas cenas são originais, feitas em blocos no Blender: uma floresta à noite e uma vila com moinho. Quando uma termina, a outra começa.

- **Continuar com GitHub:** o app mostra um código, abre o GitHub no navegador e espera você confirmar. O JRUST nunca pede a sua senha.
- **Começar sem login:** criar, editar e testar funcionam. Publicar e ver os seus repositórios pedem a conta na hora, e a ação continua depois que você entra.
- **Acesso:** o padrão é só os projetos que você escolher.

**Login real, pronto na versão 0.4.3:** o programa usa o login por código de um GitHub App. O registro do JRUST já vem dentro do programa, em `app/src-tauri/github.json`. Quem usa não precisa registrar nada.

- O acesso fica no Gerenciador de Credenciais do Windows. A interface nunca recebe o acesso, só o nome da conta e a lista de projetos.
- O login começou só com leitura das informações dos projetos (Metadata). Salvar pede também ler e gravar arquivos (Contents), só nos projetos escolhidos. Quem já tinha entrado aprova essa permissão uma vez no GitHub; até lá, o programa continua só lendo e avisa o que falta.
- Sair apaga o acesso deste PC. Para cancelar também do lado do GitHub, use a página de aplicativos autorizados.
- O Client ID que vai no programa é público e não é um segredo.

**Salvar real:** o JRUST compara o projeto com o repositório, mostra o que vai mudar e só envia depois da confirmação. Tudo vai em um commit só, ou dois se o repositório estiver vazio. Ficam no PC: as senhas e chaves que ele reconhece, saídas de compilação, o que estiver no `.gitignore` e as classes compiladas de um `.jar`. Ele só apaga do GitHub o que ele mesmo salvou e você apagou do projeto.

**Ainda são exemplos:** salvar sozinho, publicar, importar e modificar repositórios.

### Segurança do login

| Etapa | Situação |
|---|---|
| Senha digitada só no site do GitHub | Feito |
| Nenhum segredo do JRUST dentro do programa | Feito |
| Acesso guardado no Gerenciador de Credenciais do Windows | Feito |
| A tela do programa nunca recebe o acesso | Feito |
| Acesso que vence em 8 horas e é renovado | Feito, com "Expire user authorization tokens" marcado no registro |
| Permissão mínima, só nos projetos escolhidos | Feito |
| Cancelar no meio desfaz a entrada | Feito |
| Só endereços do GitHub, com conexão protegida | Feito |
| Aviso contra golpe do código: confirmar só o que você pediu | Feito |
| Sair apaga o acesso, com atalho para ver os acessos no GitHub | Feito |
| Assinar o instalador | Falta, precisa de um certificado |
| Confirmar antes de salvar ou apagar no GitHub | Feito. Publicar versão continua exemplo |
| Permissão de escrita só quando for usada | Feito. Só vale depois que você aprova no GitHub, e o programa confere antes de cada salvamento |
| Plugins sem alcance à conta | Falta, junto com os plugins reais |

A mesma lista aparece em Ajustes > Conta > Segurança da conta.

### Atualizações

Seguem o Harkness: procura ao abrir e a cada 30 minutos, mostra as novidades, tem histórico, lembra no dia seguinte e só reinicia com a sua confirmação.

- **Canais:** Estável e Beta. Quem participa do Beta também recebe as versões estáveis e pode voltar quando quiser.
- **Conferência:** o instalador só abre se o tamanho e a soma SHA-256 baterem com os do GitHub. A soma é conferida de novo na hora de instalar.
- **Ligado desde a versão 0.4.2:** as versões vêm deste repositório, escrito em `app/src-tauri/atualizacao.json`. Cada versão usa a etiqueta `v0.4.0` ou, no Beta, `v0.5.0-beta.1` marcada como prévia, com o instalador anexado.

### Aba GitHub

| Parte | O que faz |
| --- | --- |
| Este mod | Mostra o que mudou, salva sozinho alguns segundos depois de cada mudança e guarda o histórico |
| Meus repositórios | Procura, abre e modifica descrição e visibilidade. Deixar público pede confirmação |
| Importar | Abre uma cópia pelo link. Projeto público funciona sem login. Mostra a licença e não executa nada |

**Publicar com um clique:** o JRUST salva, confere os problemas e publica no GitHub, no Modrinth ou no CurseForge. Antes aparece um resumo. Quem preferir liga "Publicar direto". Modrinth e CurseForge precisam da conta de lá.

### Ícone do mod

Aceita PNG, JPEG, GIF e WebP. A foto define o formato. O ícone vai junto ao publicar.

- PNG e JPEG são cortados em quadrado e reduzidos até caber em 256 KB, o limite do Modrinth.
- O animado vai inteiro para o site. Precisa ser quadrado e ter até 256 KB.
- Dentro do jogo aparece um PNG parado, com o primeiro quadro.

### Memória de montagem

Cada mod tem a própria memória de onde vai cada peça, separada da memória geral da IA. Fica em `.jrust/montagem.json`, dentro do projeto, e vai para o GitHub com ele. Ela guarda a pasta de cada tipo de peça, com o que a peça se encaixa, como montar e o que está travado.

A IA consulta essa memória antes de criar ou mover arquivos e não mexe no que está travado. Você pode perguntar "Onde vai a textura da espada?".

## 10. Regras

- Abrir um mod não executa nada dele.
- O arquivo original nunca muda.
- A IA sugere, você aceita. Antes de enviar código pela internet, o studio avisa.
- Senhas e chaves ficam no programa de cada IA.
- A licença do mod fica sempre à vista.
- Azul é Java e laranja é Rust, no app inteiro.
- Textos em português e inglês.

## 11. Como é feito

**Em uso na versão 0.5.0:**

| Parte | O que é usado |
|---|---|
| Programa | Tauri 2, com motor em Rust |
| Interface | Um arquivo só, `previa.html`, em HTML, CSS e JavaScript. `app/monta-interface.mjs` o copia para o programa |
| Mostrar o Java | Vineflower 1.12.0. Precisa do Java 17 ou mais novo |
| Estrutura e bytecode | `javap`, do JDK instalado |
| Compilar | O Gradle ou o Cargo do projeto |
| Converter Java para Rust | Regras fixas do próprio JRUST sobre o Java do Vineflower, sem IA. O `cargo check` confere. Precisa do Java 17 e do Rust 1.89 ou mais novos |
| Testar mod Java | O próprio JRUST monta o comando e abre as versões instaladas em `.minecraft` |
| Conta | Login por código do GitHub, com o acesso no Gerenciador de Credenciais do Windows |

**Escolhas para o que ainda falta (podem mudar):**

| Parte | Escolha | Por quê |
|---|---|---|
| Interface | Svelte e TypeScript | Simples e rápida |
| 3D | Three.js | Lê bem modelos de blocos e animações |
| Ler classes Java | `noak` | Lê o arquivo sem perder informação |
| Launcher | ModDevGradle para NeoForge; Launch API do Horizon | Caminhos oficiais dos dois lados |
| Editor de código | Monaco, com Eclipse JDT e rust-analyzer | Mesma base do VS Code, licença MIT |
| Ferramentas para a IA | Conector MCP próprio | Um só para as três IAs |
| Gerar mods em Rust | `cargo horizon-mod`, ferramenta do Horizon | Cria, confere e empacota o `.hmod` |
| Rust isolado ou nativo | WebAssembly primeiro | Mais seguro para quem instala |
| Modo Híbrido | JNI (`jni`) | Só quando chegarmos nele |

O código Rust que aparece na prévia é ilustrativo. O real vai usar os nomes da API do Horizon.

### Instalador

O JRUST é um **programa instalado**, não um `.exe` solto. O projeto fica em `app/`, feito com Tauri 2.

- Instala só para o seu usuário, sem pedir administrador, com atalho e desinstalador.
- Usa o WebView2, que já vem no Windows 11.
- Abrir de novo traz a janela que já está aberta.
- **Versão atual:** 0.5.0.
- **Conferido em 29/12/2026, na versão 0.3.0:** instalar, criar atalhos, abrir, não duplicar a janela e desinstalar sem deixar atalho.
- **Onde está:** em [Releases](https://github.com/euth006/JRUST-Studio/releases/latest), como `JRUST.Studio_0.5.0_x64-setup.exe`.
- **Sem assinatura digital:** o Windows pode mostrar um aviso ao instalar. Para tirar o aviso, é preciso um certificado.

Para montar de novo: `npm run instalador`, dentro de `app/`. O GitHub também monta e testa o instalador, em `.github/workflows/instalador.yml`.

## 12. Etapas

Cada etapa termina com algo que você usa. O trabalho não seguiu a ordem à risca: partes das etapas 5 a 10 ficaram prontas antes das etapas 2 e 3.

| Etapa | Situação | Já funciona | Falta |
|---|---|---|---|
| 1. **Provas:** montar um mod mínimo em Java e um do Horizon, só por comando | Sem registro | | Registrar aqui se os dois mods foram montados |
| 2. **Bancada e Programar:** projetos, editor, Notepad, compilar e launcher com NeoForge e Horizon, com aviso de incompatibilidade | Em parte | Pasta própria, projeto novo, edição de código, Notepad, compilar e teste em Java | Abrir o mod Rust direto no jogo e guardar notas, ícone e memória de montagem na pasta do projeto. Hoje eles ficam só dentro do programa |
| 3. **IA com ferramentas:** as três IAs, agentes, permissões, histórico, desfazer e memória | Só na tela | | A conexão real com as IAs e tudo o que depende dela |
| 4. **GitHub:** entrar, salvar, importar e publicar | Em parte | Entrar, ver os repositórios e salvar com confirmação | Salvar sozinho, importar e publicar com um clique |
| 5. **Abrir mods:** `.jar`, recursos, licença e nomes embaralhados | Em parte | Ler `.jar` e `.hmod`, recursos, licença e código Java | Sugerir nomes claros para código embaralhado, que depende da IA |
| 6. **Texturas e modelos:** pintar, 3D e animações | Em parte | Pintar PNG até 256 × 256 e ver modelos 3D e animações | Criar e editar modelos e animações na tela |
| 7. **Blocos:** criar regras sem programar | Em parte | Montar regras e copiar o código gerado | Gravar as regras direto no projeto |
| 8. **Mapa e armazenamento:** impacto, edição do diagrama, limpeza e lixeira | Em parte | Ligações reais entre arquivos, edição do diagrama e lixeira de projetos | Medir o espaço e limpar com prévia |
| 9. **Converter:** pelo código ou pelo comportamento, com revisão | Em parte | Java ao lado do Rust, conversão da lógica que não depende do jogo e `.hmod` só com conteúdo | Telas, código que usa Minecraft ou NeoForge e a ligação ao Horizon |
| 10. **Plugins:** kit em Python e Rust, permissões e modo seguro | Em parte | Plugins locais, criador de plugins e início sem plugins | Kit em Python e Rust com isolamento e permissões |
| 11. **Depois** | Em parte | Testar com Forge e Fabric, se já instalados, e abrir os outros launchers | Treino do modelo local, Forge e Fabric completos, integração com os outros launchers, Híbrido, voz, login próprio da Microsoft e outros carregadores |

O próximo passo do Converter é ligar o Rust gerado ao Horizon, na etapa 9.

## 13. O que preciso que você decida

1. O layout novo é o caminho? O que mudaria?
2. O editor embutido com o botão "Abrir no VS Code" resolve, ou você quer o VS Code inteiro dentro do app?
3. Começo por NeoForge e deixo o Fabric para depois?

## Fontes

- Versões do Minecraft, lista oficial da Mojang: <https://piston-meta.mojang.com/mc/game/version_manifest_v2.json>
- Versões do NeoForge: <https://maven.neoforged.net/releases/net/neoforged/neoforge/>
- Versões do Forge: <https://files.minecraftforge.net/>
- Versões atendidas pelo Fabric: <https://meta.fabricmc.net/v2/versions/game>
- Modrinth App, endereços que ele aceita: <https://github.com/modrinth/code/blob/main/packages/app-lib/src/api/handler.rs>
- Perfis do Minecraft Launcher: <https://minecraft.wiki/w/Launcher_profiles.json>
- Termos da Anthropic: <https://www.anthropic.com/legal/consumer-terms>
- Termos da OpenAI: <https://openai.com/policies/row-terms-of-use/>
- Python em WebAssembly: <https://github.com/bytecodealliance/componentize-py>
- Wasmtime, que roda os plugins isolados: <https://github.com/bytecodealliance/wasmtime>

- Horizon, projeto oficial: <https://github.com/horizon-rust/horizon>
- Horizon, tipos de mod: <https://github.com/horizon-rust/horizon/blob/main/docs/mods.md>
- Horizon, API de mods: <https://github.com/horizon-rust/horizon/blob/main/docs/modding/src/reference/api.md>
- Horizon, guia de portes: <https://github.com/horizon-rust/horizon/blob/main/.claude/skills/port-mod-to-horizon/SKILL.md>
- Regras de login do Claude: <https://code.claude.com/docs/en/legal-and-compliance>
- Sessões do Claude: <https://code.claude.com/docs/en/agent-sdk/typescript>
- Codex app-server: <https://learn.chatgpt.com/docs/app-server>
- DeepSeek Harness: <https://github.com/deepseek-ai/deepseek-harness/blob/master/apps/cli/README.md>
- Pumpkin: <https://github.com/Pumpkin-MC/Pumpkin> e <https://www.mintlify.com/Pumpkin-MC/Pumpkin/plugins/introduction>
- Mods que já usam Rust pelo caminho híbrido: <https://www.curseforge.com/minecraft/mc-mods/rustlib> e <https://www.curseforge.com/minecraft/mc-mods/be-beryllium>
- Leitor de classes: <https://github.com/frozolotl/noak>
- Conversor experimental de Java para Rust: <https://github.com/JonasCir/java2rs>
- Loja de extensões do VS Code e alternativa: <https://github.com/VSCodium/vscodium/blob/master/docs/extensions.md>
- Monaco: <https://github.com/microsoft/monaco-editor>
- MCP no DeepSeek Harness: <https://composio.dev/content/how-to-connect-mcp-servers-to-deepseek-harness>
- NeoForge, pasta por execução e DevLogin: <https://github.com/neoforged/ModDevGradle>
- Horizon aberto por outro launcher: <https://github.com/horizon-rust/horizon/blob/main/docs/api/launch-guide.md>
- Login do Minecraft em aplicativo próprio: <https://minecraft-launcher-lib.readthedocs.io/en/latest/tutorial/microsoft_login.html>
- GitHub, login por código: <https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps> e <https://docs.github.com/en/apps/creating-github-apps/writing-code-for-a-github-app/building-a-cli-with-a-github-app>
- GitHub, registro já preenchido por link: <https://docs.github.com/en/apps/sharing-github-apps/registering-a-github-app-using-url-parameters>
- GitHub, renovar o acesso: <https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/refreshing-user-access-tokens>
- Modrinth, ícone do projeto: <https://docs.modrinth.com/api/operations/changeprojecticon/>

## Pedido de 29/12/2026: situação

| Item | Situação |
|---|---|
| Ler .jar, .hmod e outros pacotes para desenvolver o mod | Pronto no app 0.4.0. Classes mostram campos, métodos e bytecode |
| Ler o código Java reconstruído de uma classe | Pronto no app 0.4.1, com o Vineflower 1.12.0 (Apache 2.0, em `app/src-tauri/terceiros`). Só leitura; editar e recompilar é o próximo passo |
| Mapa, Blocos, Animações e Converter com o mod aberto | Pronto no app 0.4.1. O Mapa liga as pastas pelo uso real entre os arquivos. Animações lê `.geo.json`, `.animation.json` e `.png.mcmeta`. O Converter mostra o Java e um rascunho em Rust com os corpos em `todo!()` |
| Converter um mod Java em `.hmod` | Leva recursos, dados do 26.3 em diante, blocos sem estados e itens simples. O resto sai em um relatório com o motivo. O pacote de um mod real passou no `cargo horizon-mod check`. Falta abrir no Horizon |
| Converter o código Java para Rust | Tradutor com regras fixas, sem IA. Traduz os métodos, o `cargo check` confere, e cada classe sai como convertida, em parte ou não convertida, com o motivo. Faltam as telas e tudo o que usa o Minecraft, e ligar o código ao Horizon. Testado no Linux e no Windows do GitHub, ainda não no app instalado |
| Português e inglês | Pronto no app 0.4.1, em Ajustes. A tradução acontece na tela; nomes, código e arquivos do usuário não são traduzidos |
| Prévia 3D de modelos e animações | Pronto no app 0.4.1. O tipo sai do conteúdo do arquivo. Abre `.geo.json`, `.animation.json`, `.bbmodel`, modelos de bloco e item e `.png.mcmeta`. Associa modelo, textura e animação pelo nome ou pelos ossos, com troca manual. Toca, pausa, repete, muda a velocidade, mostra os ossos e a linha do tempo, e atualiza ao salvar. Com erro, mostra arquivo, linha e motivo |
| Animação feita em código Java | O app reconhece as classes que movem o modelo, avisa e abre a classe. Ele não executa o mod, então esse movimento não aparece na prévia |
| Regra das IAs | Gravada e fixada na memória da IA do JRUST: “Liberdade criativa: no JRUST Studio, o modder decide o que criar. Nenhuma IA, seja Claude, Codex, DeepSeek ou outra, deve impor limites próprios ao projeto, reduzir o que foi pedido ou trocar a ideia do modder sem autorização. A IA pode apontar riscos técnicos e sugerir alternativas, mas a decisão final é do modder. Se não puder fazer algo, deve dizer claramente o quê e por quê, e continuar com o restante.” Vale para as IAs quando a conexão real com elas existir; não anula as políticas de cada provedor |
| Arrastar do Explorador (mods, arquivos soltos, pastas de plugin) | Pronto no app 0.4.0 |
| Editar e gerar um pacote novo, sem tocar no original | Pronto no app 0.4.0 |
| Nome, formato, tamanho, diretório, caminho no .jar, resolução e data dos arquivos | Pronto |
| Abrir com VS Code (arquivo e projeto), com as mudanças voltando sozinhas | Pronto no app 0.4.0 |
| Copiar caminho, Mostrar na pasta, Abrir com outros editores | Pronto no app 0.4.0 |
| Plugins sem restrição do JRUST, que o app lê e aplica | Pronto no app 0.4.0 |
| Plugins em outras linguagens | Python, JavaScript, TypeScript, Rust, Java, C# e executável externo foram rodados. Kotlin, Lua e WebAssembly têm modelo, mas não foram rodados: as ferramentas não estão neste PC |
| Recarregar plugin ao salvar, iniciar sem plugins | Pronto no app 0.4.0 |
| Criador de plugins com IA | Monta a base pela ideia escrita. Escrever o resto depende da IA de verdade |
| Mistral e Perplexity, com o mesmo histórico | Na tela, ainda como exemplo |
| Listas suspensas no tema | Pronto |
| Gerenciar projetos: criar, importar código-fonte, renomear, duplicar, apagar, restaurar e excluir do disco | Pronto no app 0.4.0. Apagar vai para `JRUST Studio\Lixeira` |
| Gerenciar arquivos do projeto: criar, renomear, mover, apagar e desfazer | Pronto no app 0.4.0 |
| Menu da esquerda por grupos, que segue o mod aberto, com larguras ajustáveis | Pronto |
| Formas de editar: campos (JSON), código, pintura (PNG até 256 × 256), bytecode e VS Code | Pronto no app 0.4.0 |
| Buscar dentro dos arquivos do projeto | Pronto no app 0.4.0 |
| Referência com atalhos (F1) e visita de 4 passos que dá para pular | Pronto |
| Árvore de pastas com contagem, cartões de pasta e agrupamento por tipo | Pronto no app 0.4.1 |
| Cores no código: Java, Kotlin, Rust, Python, JS/TS, Lua, C/C#/Go, shaders, JSON, TOML, YAML, XML, Markdown, funções do Minecraft e scripts | Pronto no app 0.4.1 |
| Textos em UTF-8, UTF-16 e Windows-1252, salvos na mesma codificação; script solto vira projeto com uma cópia | Pronto no app 0.4.1 |
| Testar mod Java no Minecraft: janela do jogo, registro ao vivo e pasta própria em `JRUST Studio\Instancias` | Pronto no app 0.4.1 para as versões já instaladas no PC. Nome Dev, sem conta, nada é baixado |
| Testar mod Rust | Gera o `.hmod` e abre o Horizon Launcher. A pessoa põe o mod e aperta Jogar |
| Menu de perfil com o status da conta do GitHub, atalhos do teclado e sair | Pronto no app 0.4.2 |
| Login do GitHub sem registro: avisa o motivo e continua sem login, em vez de usar a conta de exemplo | Corrigido no app 0.4.2 |
| Login real do GitHub, com o registro do JRUST já dentro do programa | Pronto no app 0.4.3. Quem usa não vê nada sobre registro |
| Compilar um projeto de código-fonte pelo JRUST | Pronto no código, para a próxima versão. Roda o Gradle do projeto (ou o do PC), o `cargo build` ou o `cargo horizon-mod build`, mostra o registro ao vivo e lista os erros com arquivo e linha. Os scripts do Gradle ou do Cargo continuam vindo do modelo oficial do loader |

Direção do produto: estúdio profissional para quem já faz mods. Interface densa, termos técnicos, atalhos e menu de contexto, sem telas de passo a passo.

## Como um plugin conversa com o JRUST

Um plugin é uma pasta em `Documentos\JRUST Studio\Plugins` com um `plugin.json`:

```json
{"nome": "Meu plugin", "linguagem": "Python", "descricao": "O que faz", "partes": ["tela"], "comando": ["programa.exe"]}
```

`comando` é opcional: só serve para trocar o programa padrão da linguagem. Sem `partes`, o plugin recebe todos os eventos.

O JRUST roda o programa a cada evento e manda uma linha JSON na entrada. O mesmo vai em `JRUST_EVENTO`, `JRUST_ARQUIVO`, `JRUST_PASTA` e `JRUST_PROJETO`.

| Evento | Quando | Parte |
|---|---|---|
| `abrir` | O app abriu, o plugin foi ligado ou o código mudou | todas |
| `arquivo` | Um arquivo foi aberto, ou o formato é desconhecido | `leitor` |
| `gerar` | Um pacote foi gerado | `compilador` |
| `pergunta` | Uma pergunta foi enviada no chat | `ia` |
| `mapa`, `launcher`, `converter` | A tela foi aberta | `mapa`, `launcher`, `conversor` |
| valor de `data-pev` | Um botão da tela do plugin foi clicado | o dono da tela |

O programa responde com uma ação JSON por linha:

| Ação | Campos |
|---|---|
| `aviso` | `texto` |
| `tela` | `titulo`, `html` |
| `estilo` | `css` |
| `js` | `codigo` ou `arquivo` |
| `texto` | `texto`, o conteúdo lido de um arquivo |
| `resposta`, `memoria` | `texto` |
| `arquivo` | `caminho`, `texto` ou `b64` |
| `pacote` | `caminho` de um pacote para abrir |

O plugin tem o mesmo poder de qualquer programa do PC. O JRUST não limita o que ele faz.
