# MineLaucher

Launcher nativo para Linux, escrito em Rust com GTK4 e Libadwaita. O projeto não utiliza HTML, CSS web ou JavaScript.

## Estado do projeto

### Implementado
- Preparação idempotente da estrutura de armazenamento própria (perfis, prefixos, runtime, downloads, logs e addons), sem tocar em instalações externas.
- Interface GTK4 com tema escuro violeta e navegação entre Launcher, Addons, MCPDL, CurseForge e Configurações.
- Menu lateral dividido por áreas, busca por seção sincronizada com a navegação e atalhos para a biblioteca local.
- Página Addons com acesso direto à biblioteca local e importação segura de arquivos `.mcpack` e `.mcaddon`, sem sobrescrever pacotes existentes.
- Página Configurações com atalhos funcionais para dados e logs, preparação da estrutura e informações do aplicativo.
- Seleção dos perfis de avaliação e completo, com diretórios separados.
- Diagnóstico local somente leitura do host Android: arquitetura, KVM, Binder/BinderFS, Wayland/X11, manifestos Vulkan, RAM, espaço em disco e descoberta de ferramentas; diagnóstico UMU/Proton mantido apenas como protótipo legado.
- Protótipo legado: preparação e visualização de um plano de execução UMU, sem iniciar o jogo.
- Protótipo legado: prefixos Wine separados por edição (`prefixes/trial` e `prefixes/full`).
- Protótipo legado: descoberta somente leitura de executáveis Windows locais; a presença do arquivo não comprova licença.
- Protótipo legado: busca do UMU gerenciado em `runtime/umu/umu-run`, com fallback para `umu-run` no PATH.
- Detecção do BedrockOnLinux via Flatpak permanece no módulo de compatibilidade legado; a interface principal não depende mais dele.
- A ação principal da interface executa o diagnóstico Android somente leitura; ainda não inicia um runtime nem o Minecraft.
- Pastas de configuração, dados e cache seguem os diretórios XDG.
- Registro de inicialização e erros em arquivo de log.
- Motor de downloads assíncrono com transferências concorrentes, retomada HTTP e validação SHA-256 opcional (ainda sem catálogo de pacotes oficiais conectado).
- Tipo `VerifiedArtifact` que só aceita metadados HTTPS, caminho absoluto e SHA-256 de 64 caracteres antes de criar uma tarefa com checksum obrigatório.
- Preparação de diretórios próprios e isolados para jogo, prefixos, runtime, downloads, logs e addons; arquivos existentes são preservados.
- Gerenciador de movimentação de arquivos em lote, sem sobrescrita silenciosa.
- Detecção de distribuição Linux e gerenciadores de pacotes.
- Workflow de CI para compilar e executar os testes.

### Ainda planejado
- Login e perfil MineLaucher.
- Autenticação Microsoft oficial (Device Code Flow), Xbox Live/XSTS e verificação de licença, sem armazenar senha Microsoft.
- Gerenciador de runtime Android independente, com backend escolhido após testes de compatibilidade e processo de jogo monitorado.
- Catálogo e pesquisa reais para MCPDL e CurseForge.
- Gerenciador visual de arquivos e addons.
- Progresso de downloads conectado à interface.
- Catálogo assinado/confiável de metadados de artefatos oficiais; o tipo `VerifiedArtifact` valida formato e integridade, mas não autentica sozinho a origem do manifesto.
- Instalação e atualização por fontes autorizadas e compatíveis.
- Pacotes Flatpak, DEB e AppImage.

Os itens planejados não são apresentados como funcionalidades já disponíveis.

## Arquitetura do runtime Android

O alvo atual é executar Minecraft Bedrock para Android em um runtime separado, iniciado sob demanda e encerrado após o jogo fechar. A arquitetura e os backends candidatos estão em [docs/android-runtime-architecture.md](docs/android-runtime-architecture.md). O protótipo anterior UMU/Proton está documentado como legado em [docs/bedrock-runtime-architecture.md](docs/bedrock-runtime-architecture.md).

## Roteiro de desenvolvimento

A ordem de implementação, os critérios de segurança e as próximas etapas estão em [docs/development-roadmap.md](docs/development-roadmap.md). O foco atual é concluir o launcher independente antes de iniciar o projeto MineHub ou recursos de servidor.

## Requisitos de desenvolvimento

Em Debian/Kali:

```bash
sudo apt update
sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev
```

Instale Rust estável pelo rustup e execute:

```bash
cargo check
cargo test
cargo run
```

## Instalar no menu de aplicativos/jogos

No Debian, BunsenLabs, Ubuntu e derivados, com Rust/Cargo e as dependências GTK4 instaladas:

```bash
git clone -b teste https://github.com/bemvindojhonatan-bot/minelaucher.git
cd minelaucher
chmod +x scripts/install-desktop.sh
./scripts/install-desktop.sh
```

O instalador compila a versão release, copia o executável para `~/.local/bin/minelaucher`, registra o atalho em `~/.local/share/applications/` na categoria `Game` e instala o ícone roxo do MineLaucher em `~/.local/share/icons/hicolor/`. Não precisa de permissões de administrador. O menu também recebe palavras-chave para localizar o launcher por “Minecraft” ou “Bedrock”.

Para remover somente o atalho e o binário instalados pelo script:

```bash
rm -f ~/.local/share/applications/com.minelaucher.Launcher.desktop ~/.local/bin/minelaucher ~/.local/share/icons/hicolor/scalable/apps/com.minelaucher.Launcher.svg
```

## Estrutura

- `src/main.rs`: inicialização da aplicação.
- `src/ui/`: interface GTK.
- `src/core/`: downloads, instalação, arquivos, logs e caminhos.
- `src/platform/`: detecção e integração com o Linux.

## Integração Bedrock

O alvo atual é Minecraft Bedrock para Android. O gerenciador Android ainda não foi implementado e nenhum backend foi aprovado. O diagnóstico do host já está disponível na página Launcher, mas é somente leitura: não instala pacotes, não carrega módulos do kernel e não inicia o Android.

O MineLaucher não baixa nem redistribui o jogo. A instalação deve ocorrer pelo Google Play oficial em um runtime compatível, usando a conta e a licença do próprio usuário. A interface não solicita a senha Google. O BedrockOnLinux permanece apenas como integração de compatibilidade no código; não é requisito para abrir o MineLaucher e não é acionado pela ação principal.

### Protótipo anterior Windows/UMU

As pastas abaixo pertencem ao protótipo anterior de execução Windows, não ao runtime Android final:

- `~/.local/share/minelaucher/games/trial/`
- `~/.local/share/minelaucher/games/full/`
- `~/.local/share/minelaucher/prefixes/trial/`
- `~/.local/share/minelaucher/prefixes/full/`

A busca por `umu-run` e pelos executáveis `Minecraft.Windows.exe` / `Minecraft.exe` permanece no código como experimento legado. Ela não inicia Minecraft Android e não comprova licença.
