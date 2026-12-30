# MineLaucher

Launcher nativo para Linux, escrito em Rust com GTK4 e Libadwaita. O projeto não utiliza HTML, CSS web ou JavaScript.

## Estado do projeto

### Implementado
- Interface GTK4 com tema escuro violeta e navegação entre Addons, MCPDL e CurseForge.
- Detecção do aplicativo BedrockOnLinux instalado via Flatpak.
- Ação **Jogar** inicia o BedrockOnLinux quando ele está instalado.
- Pastas de configuração, dados e cache seguem os diretórios XDG.
- Registro de inicialização e erros em arquivo de log.
- Motor de downloads assíncrono com transferências concorrentes, retomada HTTP e validação SHA-256 opcional.
- Gerenciador de movimentação de arquivos em lote, sem sobrescrita silenciosa.
- Detecção de distribuição Linux e gerenciadores de pacotes.
- Workflow de CI para compilar e executar os testes.

### Ainda planejado
- Login e perfil MineLaucher.
- Autenticação Microsoft oficial e verificação de licença, sem armazenar senha Microsoft.
- Catálogo e pesquisa reais para MCPDL e CurseForge.
- Gerenciador visual de arquivos e addons.
- Progresso de downloads conectado à interface.
- Instalação e atualização por fontes autorizadas e compatíveis.
- Pacotes Flatpak, DEB e AppImage.

Os itens planejados não são apresentados como funcionalidades já disponíveis.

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

## Estrutura

- `src/main.rs`: inicialização da aplicação.
- `src/ui/`: interface GTK.
- `src/core/`: downloads, instalação, arquivos, logs e caminhos.
- `src/platform/`: detecção e integração com o Linux.

## Integração Bedrock

O MineLaucher não baixa nem distribui o jogo. A ação **Jogar** inicia a instalação existente do BedrockOnLinux quando detectada via Flatpak. A aquisição do Minecraft e a autenticação devem ocorrer pelos canais oficiais compatíveis.
