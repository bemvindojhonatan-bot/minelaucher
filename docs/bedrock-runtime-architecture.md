# Protótipo anterior: runtime Windows/UMU

> Este documento descreve uma direção técnica anterior. O alvo atual do MineLaucher é executar Minecraft Bedrock para Android em um runtime separado. O código UMU/Proton ainda presente no repositório é legado experimental e não deve ser tratado como o backend final.

O protótipo anterior investigou executar a edição Windows do Bedrock por UMU/Proton/Wine, com perfis separados e prefixos próprios. Essa abordagem não corresponde ao requisito atual de executar a versão Android e não deve receber novas funcionalidades até que a arquitetura Android seja validada.

## Componentes legados

- core/runtime.rs: descoberta de UMU, executável Windows local, perfis, prefixos e prévia de plano de execução.
- core/download.rs: motor genérico de downloads; não é autorização para baixar conteúdo do Minecraft.
- platform/distro.rs: identificação da distribuição Linux.

O plano de execução UMU é somente uma prévia. Ele não autentica uma conta, não verifica licença e não inicia o jogo. A integração legada BedrockOnLinux também permanece separada.

## Direção atual

A arquitetura aprovada para investigação está em [android-runtime-architecture.md](android-runtime-architecture.md). O primeiro passo é diagnóstico somente leitura e uma abstração de backend testável. Nenhum backend Android foi aprovado ou implementado ainda.