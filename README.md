# MineLaucher

Launcher nativo para Linux, escrito em Rust. O projeto começa com uma base GTK4 + Libadwaita, sem HTML, CSS ou JavaScript.

## Estado atual

- [x] Estrutura inicial Rust
- [x] Janela GTK4 nativa
- [ ] Tela inicial do launcher
- [ ] Detecção do ambiente e dependências
- [ ] Integração com Minecraft Bedrock
- [ ] Gerenciamento de instalações e perfis
- [ ] Empacotamento Linux (.deb / AppImage)

## Requisitos de desenvolvimento

Em Debian/Kali:

```bash
sudo apt update
sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev
```

Instale o Rust pelo rustup e execute:

```bash
cargo run
```

## Arquitetura inicial

- `src/main.rs`: inicialização do aplicativo e janela principal.
- `src/ui/`: componentes da interface GTK.
- `src/core/`: lógica do launcher, isolada da interface.
- `src/platform/`: integração com recursos específicos do Linux.

A integração com Minecraft será implementada em módulos separados, para que a interface não dependa diretamente do motor de instalação.
