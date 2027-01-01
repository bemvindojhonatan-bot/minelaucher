# Integração do MineLaucher com o menu do Linux

O pacote inclui um arquivo Desktop Entry com o ID `com.minelaucher.Launcher`.
Ele permite que ambientes compatíveis com XDG exibam o MineLaucher no menu de
aplicativos, desde que o executável `minelaucher` esteja instalado no `PATH`.

## Instalação por usuário

Na raiz do repositório:

```bash
chmod +x scripts/install-desktop-entry.sh
./scripts/install-desktop-entry.sh
```

O instalador copia o arquivo para
`$XDG_DATA_HOME/applications` (ou `~/.local/share/applications`) e atualiza
o banco de dados de entradas desktop quando `update-desktop-database` existe.
Não usa sudo e não altera arquivos do sistema.

## Estado de “Abrir com”

A associação de `.mcworld`, `.mcpack` e `.mcaddon` **não é registrada ainda**.
O aplicativo atual não implementa o recebimento/importação desses arquivos pelo
sinal `GApplication::open`; registrar os MIME types antes disso faria o Linux
abrir o launcher e descartar o arquivo. A próxima etapa deve implementar o
recebimento, validar extensão/tipo e apresentar uma confirmação antes de copiar
ou importar conteúdo. Só depois os MIME types devem ser adicionados ao Desktop
Entry.

## Desinstalação

```bash
rm -f "${XDG_DATA_HOME:-$HOME/.local/share}/applications/com.minelaucher.Launcher.desktop"
```

A desinstalação remove apenas o atalho do usuário; não remove o executável,
configurações, dados, jogos ou addons.
