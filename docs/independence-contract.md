# Contrato de independência do MineLaucher

**Status:** requisito obrigatório de arquitetura.

O MineLaucher deve ser um aplicativo de launcher completo, não uma interface que depende de outro launcher para abrir o jogo.

## Obrigatório

- Interface, configurações, perfis, logs e estado do jogo sob controle do MineLaucher.
- Runtime Manager próprio, com ciclo de vida iniciado e monitorado pelo MineLaucher.
- Ação Jogar deve abrir o jogo pelo backend integrado, não encaminhar para a interface de outro launcher.
- Instalação, atualização e autenticação devem usar fluxos autorizados e documentados.
- Encerrar somente processos criados pela sessão atual do MineLaucher.
- Backends intercambiáveis atrás de contratos internos estáveis.

## Proibido como dependência obrigatória

- BedrockOnLinux.
- mcpelauncher-ui-qt ou a interface de qualquer outro launcher.
- Pastas privadas, bancos de dados ou sessões pertencentes a launchers externos.
- Exigir que o usuário instale e configure manualmente outro launcher para que MineLaucher funcione.

## Reutilização de componentes

Bibliotecas, runtimes e código de terceiros podem ser avaliados como componentes internos quando a licença permitir. Isso não transforma o launcher externo em uma dependência de execução. O MineLaucher deve controlar a integração e apresentar sua própria interface, configuração e ciclo de vida.

## Critérios para considerar a independência concluída

1. Instalar e abrir MineLaucher em um Linux limpo sem outro launcher Bedrock instalado.
2. Diagnosticar e preparar seu backend sem delegar a interface a outro launcher.
3. Autenticar e instalar o jogo por um fluxo oficial compatível.
4. Iniciar Minecraft pela ação Jogar do MineLaucher.
5. Mostrar progresso, logs e erros no próprio MineLaucher.
6. Fechar o jogo e encerrar somente os processos da sessão que o MineLaucher iniciou.
7. Confirmar que o aplicativo continua abrindo e diagnosticando quando qualquer launcher de terceiros está ausente.

A ausência de um launcher externo nunca deve ser classificada como erro fatal do MineLaucher.
