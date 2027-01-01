# Arquitetura do runtime Android

## Objetivo confirmado

O MineLaucher será uma interface Linux nativa em Rust/GTK4. O Minecraft Bedrock será executado em um ambiente Android separado do processo da interface.

O launcher não será um Android completo embutido no GTK. Ele deverá gerenciar um runtime externo, iniciado sob demanda e encerrado quando o Minecraft fechar. Não deve manter Android, serviços ou outros aplicativos rodando em segundo plano quando o jogo não estiver aberto.

## Separação de processos

1. **MineLaucher (GTK/Rust):** interface, configurações, diagnóstico, downloads autorizados e estado do jogo.
2. **Android Runtime Manager:** detecta, prepara, inicia, monitora e encerra o backend Android escolhido.
3. **Minecraft para Android:** instalado pelo próprio usuário por um canal oficial compatível, com a conta e licença verificadas pelo Google Play.

A interface GTK não deve bloquear enquanto o runtime inicializa. A comunicação entre launcher e gerenciador deverá usar IPC local com mensagens tipadas e limites de tempo. O gerenciador precisa manter o PID/grupo de processos que iniciou para encerrar somente os processos pertencentes à sessão do jogo.

## Backends candidatos

O runtime deve ser modular, permitindo mais de um backend sem amarrar a interface a uma tecnologia específica.

| Backend | Vantagens | Limitações a validar |
|---|---|---|
| Android Compatibility Layer (ACL) | Executa APKs diretamente no Linux, sem imagem Android completa; ART no host e tradução ARM64 → x86-64 | Projeto muito inicial; exige Wayland; Binder/IPC não implementado; bundle inclui runtime; compatibilidade do Bedrock e Google Play desconhecida |
| Waydroid | Integração Linux por container e suporte a componentes Android mais completos | Exige Wayland e Binder; imagem de sistema e consumo real precisam ser avaliados |
| Android Emulator (SDK oficial) | Imagens oficiais e opção de imagem com Google Play quando disponível | Potencialmente mais pesado; exige KVM/recursos gráficos adequados e testes de desempenho |

A prioridade de investigação é **ACL**, sem declará-lo backend funcional. A ausência de Binder/IPC é um risco importante para jogos e serviços Android; não presumir que o Bedrock inicia apenas porque um APK simples abre. A avaliação detalhada está em [docs/acl-evaluation.md](acl-evaluation.md).

Nenhum backend está aprovado como padrão ainda. A escolha depende de testes reais e de uma matriz de compatibilidade por distribuição, kernel, sessão gráfica, CPU e GPU. O ACL é apenas o primeiro candidato a investigar, não uma escolha definitiva. Não assumir que qualquer backend funciona em toda instalação Linux.

## Regras de inicialização e encerramento

- Não iniciar Android automaticamente ao abrir o MineLaucher.
- Iniciar o backend somente após o usuário solicitar **Jogar** e o diagnóstico confirmar os requisitos.
- Abrir apenas o Minecraft, não uma sessão de uso geral para vários aplicativos.
- Monitorar o processo do jogo e detectar encerramento, falha ou timeout.
- Ao fechar o jogo, encerrar a sessão Android criada pelo launcher e confirmar que os processos iniciados por essa sessão terminaram.
- Não matar processos Android que já estavam ativos antes da sessão do MineLaucher.
- Se o runtime falhar, mostrar diagnóstico e logs; não tentar instalar módulos de kernel ou alterar o sistema silenciosamente.
- Não apagar mundos, dados do jogo ou arquivos pessoais ao encerrar o runtime.

## Google Play, conta e licença

O launcher não deve solicitar nem armazenar a senha Google. O usuário deve autenticar-se na interface oficial do Google Play dentro de uma imagem/runtime compatível. A instalação e atualização do Minecraft devem respeitar a conta, a licença e os termos oficiais.

Não extrair APK de dispositivos, não contornar verificação de licença e não redistribuir o jogo. O MineLaucher também não deve incluir imagens Android com componentes proprietários do Google sem autorização de redistribuição.

## Diagnóstico de compatibilidade

Antes de oferecer a instalação, verificar e exibir separadamente:

- Arquitetura da CPU e recursos de virtualização (quando exigidos pelo backend).
- Kernel em execução e disponibilidade de Binder/BinderFS (quando exigidos).
- Sessão gráfica: Wayland ou X11.
- Aceleração gráfica e drivers Vulkan/OpenGL.
- Memória disponível e espaço em disco.
- Dependências do backend e permissões necessárias.

Um módulo Binder presente no disco não significa que esteja carregado, que os dispositivos estejam disponíveis ou que o backend esteja funcional. Um diagnóstico deve testar cada etapa e nunca carregar módulos, alterar permissões ou instalar pacotes sem confirmação explícita.

## Ambiente de desenvolvimento já observado

No computador de teste foi observado Linux x86-64 em sessão X11, Intel HD Graphics 4600, OpenGL acelerado, Vulkan Intel 1.2 com suporte Haswell incompleto e ausência de Weston/Cage no momento do diagnóstico. O ACL documenta suporte somente a Wayland; portanto, o ambiente gráfico atual ainda não atende ao requisito declarado. Não foi instalado nem iniciado nenhum runtime durante a avaliação.

## Estado atual

O gerenciador Android ainda não está implementado. O código UMU/Proton existente é um protótipo anterior de execução Windows e não é o runtime Android. Ele não deve ser apresentado como o mecanismo final de execução do Minecraft.

O módulo de diagnóstico somente leitura já está implementado e pode ser executado pela página Launcher. A próxima etapa é criar uma interface de backend testável com mocks; só depois dos testes de compatibilidade deve ser criado o primeiro adaptador real.