# Arquitetura do runtime Bedrock

## Objetivo

O MineLaucher deve ser um launcher Linux nativo, escrito em Rust/GTK4. O aplicativo BedrockOnLinux não será um requisito de interface nem um processo obrigatório. Isso não significa que todos os componentes de compatibilidade possam ser eliminados: o jogo Windows continua precisando de uma camada compatível, como UMU/Proton/Wine e seus componentes gráficos.

## Dois perfis, uma base técnica

O launcher mantém dois perfis de dados isolados:

| Perfil | Diretório do jogo | Prefixo |
|---|---|---|
| Avaliação | `games/trial` | `prefixes/trial` |
| Completo | `games/full` | `prefixes/full` |

Os perfis são separados para evitar misturar arquivos e estado do Wine. O perfil de avaliação não remove limites, não cria uma licença e não dispensa autenticação que a Microsoft exigir. A edição completa só poderá ser iniciada após autenticação e verificação oficial de acesso.

## O que foi observado no BedrockOnLinux

O arquivo upstream `bol/launch.py` é uma camada de orquestração extensa, não um pequeno executável independente. O fluxo depende de módulos de autenticação, configuração, prefixos, seleção de builds, preparação do engine, UMU/Proton e monitoramento do processo. Copiar somente esse arquivo não produziria um launcher funcional.

O MineLaucher usa essa análise como referência de arquitetura, mas não incorpora o arquivo nem afirma ser compatível com todos os seus fluxos. Antes de adaptar qualquer trecho, é necessário revisar o arquivo, os avisos de copyright e as licenças de cada dependência.

### Licenças e componentes externos

O código de orquestração consultado declara licença MIT; qualquer adaptação futura deve preservar os avisos de copyright e incluir a licença aplicável. O Xodus consultado é distribuído sob GPL-3.0. Ele não deve ser incorporado ou ligado ao binário do MineLaucher sem uma revisão específica das obrigações da GPL; se vier a ser utilizado, a integração deve ser projetada e licenciada conscientemente, mantendo clara a separação entre processos quando aplicável. O MineLaucher não copia nem redistribui esses componentes neste momento.

Referências upstream:
- BedrockOnLinux: https://github.com/Wyze3306/BedrockOnLinux
- Orquestração: https://github.com/Wyze3306/BedrockOnLinux/blob/main/bol/launch.py
- UMU: https://github.com/Open-Wine-Components/umu
- Xodus: https://github.com/xodus-gaming/xodus

## Separação de responsabilidades

- `core/runtime.rs`: descoberta de UMU, executável local, perfis, prefixos e plano de execução.
- `core/installation.rs`: detecção somente leitura da integração legada.
- `core/download.rs`: mecanismo genérico de downloads; não é autorização para baixar conteúdo do Minecraft.
- `platform/distro.rs`: identificação da distribuição e gerenciadores de pacotes.
- `ui/`: interface GTK4; não deve conter regras de autenticação ou licença.

## Etapas antes de habilitar Jogar

1. Implementar Microsoft Device Code Flow usando o client ID oficial registrado para o aplicativo.
2. Trocar o token Microsoft por tokens Xbox Live/XSTS conforme o fluxo oficial.
3. Consultar Minecraft Services e validar a identidade/acesso aplicável à edição selecionada.
4. Implementar a aquisição/instalação somente por uma fonte autorizada e compatível.
5. Gerenciar UMU/Proton e seus artefatos com versões fixadas, hashes verificados e atualização atômica.
6. Construir e testar a invocação do processo em ambiente real, com logs e encerramento limpo.
7. Só então habilitar o botão Jogar independente.

Não armazenar senha Microsoft. Tokens devem ser protegidos pelo armazenamento seguro do sistema, com expiração, revogação e tratamento de falhas. Não colocar client secret em um binário desktop.

## Estado atual

O diagnóstico local é somente leitura. Encontrar `umu-run`, um executável `.exe` ou manifestos Vulkan não comprova que o jogo esteja autorizado nem que consiga iniciar. O plano UMU é uma prévia de comando, não um processo executado.

O botão de integração legada permanece separado e só abre o BedrockOnLinux quando ele já está instalado. O motor independente ainda não substitui essa integração até que as etapas de autenticação, instalação e execução sejam implementadas e testadas.
