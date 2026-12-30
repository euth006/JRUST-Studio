# JRUST Studio

Estúdio para Windows que abre, edita e testa mods de Minecraft em Java e Rust.
*Windows studio to open, edit and test Minecraft mods in Java and Rust. The app is in Portuguese and English.*

![JRUST Studio](docs/tela.jpg)

**[Baixar o instalador / Download the installer](https://github.com/euth006/JRUST-Studio/releases/latest)**

A versão de teste mais nova, com o que está descrito abaixo, fica em [Releases](https://github.com/euth006/JRUST-Studio/releases), marcada como *Pre-release*.

## O que já funciona

- Abrir `.jar`, `.hmod`, pastas de código-fonte e scripts soltos, também arrastando do Explorer. O arquivo original nunca é alterado.
- Ler classes Java compiladas como Java, estrutura ou bytecode.
- Editar código com cores, pintar texturas e gerar um pacote novo.
- Ver modelos 3D e animações sem abrir o jogo.
- Criar um projeto novo de Fabric, NeoForge ou Forge que já compila, com os scripts do Gradle e a versão mais nova do loader. No Horizon, cria um mod de conteúdo.
- Compilar o código-fonte de um mod com o Gradle ou o Cargo do próprio projeto, sem terminal. O progresso aparece na tela, e cada erro abre o arquivo na linha certa.
- Converter para Rust a parte do código Java que não depende do jogo, com regras fixas e sem IA. Só conta como convertido o que compila, e um relatório mostra o que ficou por fazer. Precisa do Java 17 e do Rust 1.89, ou mais novos.
- Gerar um `.hmod` com texturas, modelos, idiomas e blocos e itens simples de um mod Java, e com o código em Rust quando a classe que inicia o mod é convertida.
- Mapa do que depende do quê dentro do mod.
- Testar um mod Java no Minecraft já instalado no PC, com o registro do jogo ao vivo. O JRUST não distribui arquivos do Minecraft.
- Plugins locais que mudam a leitura de arquivos e a interface.
- Dois plugins prontos, instalados pela tela Plugins: jar-to-rust, que analisa o mod antes da conversão, e [REA](https://github.com/morluto/rea), que lê as bibliotecas nativas. Os dois precisam do Node.js.
- Entrar com o GitHub, com o status da conta no menu de perfil. O JRUST nunca pede a sua senha.
- Salvar o mod aberto em um repositório seu do GitHub. Antes de enviar, o JRUST mostra o que vai mudar e espera a sua confirmação. Saídas de compilação e as senhas e chaves que ele reconhece ficam no PC. As classes de um `.jar` também não vão.

## O que ainda não funciona

- As IAs e a publicação de mods são exemplos na tela.
- Publicar versões, importar e modificar repositórios pelo app ainda são exemplos. Salvar sozinho a cada mudança também: hoje todo salvamento no GitHub pede confirmação.
- O Rust convertido vira um .hmod quando o mod começa por uma classe com `@Mod` (NeoForge) ou pelas entradas `main` e `client` do `fabric.mod.json` (Fabric) que o conversor entende. Botões, telas, teclas, o tique do jogo, arquivos de dentro do mod e outros programas que ele abre funcionam, e também itens próprios, o jogador que os usa e a parte do mundo que eles tocam. Dos mixins, passam os que o Horizon sabe imitar: começo e fim do tique, desenho por cima do HUD, telas de título e de pausa, e a pose do corpo de jogadores e mobs (`HumanoidModel` e `PlayerModel`). Os modelos próprios do mod, como chapéus e armaduras, também passam: as peças (`LayerDefinition`) e o desenho sobre o jogador ou um mob (`RenderLayer`), registrados pelos eventos do NeoForge ou pela API do Fabric. Os outros mixins e as entidades novas ainda não são convertidos, e o relatório diz o motivo de cada um.

## Instalar

O instalador não tem assinatura digital, então o Windows pode mostrar um aviso. Escolha **Mais informações** e **Executar assim mesmo**. A instalação é só para o seu usuário.

## Compilar

Precisa de Node.js, Rust (MSVC) e WebView2.

```sh
cd app
npm install
npm run abrir        # abre em desenvolvimento
npm run instalador   # gera o instalador
```

Os testes de tela abrem uma cópia do programa e usam a janela com mouse e teclado. Rodam a cada mudança no GitHub, e no seu PC assim (pede também o JDK 21):

```sh
npm run interface && npm run telas:montar && npm run telas
```

`previa.html` é a interface inteira; `app/monta-interface.mjs` a copia para dentro do programa. O lado Rust fica em `app/src-tauri/src`. O que falta fazer está nas [issues](https://github.com/euth006/JRUST-Studio/issues).

## Licença

O código do JRUST Studio usa a [licença MIT](LICENSE): você pode usar, mudar e distribuir, desde que mantenha o aviso de autoria.

Ela não cobre o que é de outras pessoas: o Vineflower, o Gradle Wrapper e a parte do JOML, com licenças próprias, e as três cenas de fundo citadas abaixo. Os componentes usados na compilação também seguem as próprias licenças.

## Créditos

- Projetos novos levam o [Gradle Wrapper](https://docs.gradle.org/current/userguide/gradle_wrapper.html), com licença Apache 2.0. Os scripts seguem os modelos oficiais do [Fabric](https://github.com/FabricMC/fabric-example-mod) (CC0), do [NeoForge](https://github.com/NeoForgeMDKs) (MIT) e do [Forge](https://github.com/MinecraftForge/MinecraftForge).
- [Vineflower](https://github.com/Vineflower/vineflower) reconstrói o código Java, com licença Apache 2.0.
- [JOML](https://github.com/JOML-CI/JOML) faz as contas de vetores e matrizes nos mods convertidos. O JRUST leva uma parte dele, com licença MIT, © Richard Greenlees e JOML; o aviso completo está em `app/src-tauri/src/traduz/modelos/joml.java`.
- As três cenas de fundo (Estrada ao entardecer, Lago da manhã e Costa verde) vêm de artes de terceiros usadas como referência. Se você é o autor, abra uma issue para receber o crédito ou pedir a remoção.

Este não é um produto oficial do Minecraft e não tem aprovação nem ligação com a Mojang ou a Microsoft.
