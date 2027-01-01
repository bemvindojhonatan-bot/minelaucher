# MineLaucher — roteiro de desenvolvimento

Este roteiro separa funcionalidades prontas, em desenvolvimento e planejadas. Nenhuma etapa futura deve ser apresentada como concluída.

## Fase 1 — Launcher Linux e runtime Android

Prioridade atual.

- [x] Interface nativa em Rust, GTK4 e Libadwaita.
- [x] Estrutura de dados própria com diretórios XDG.
- [x] Importação local de arquivos .mcpack e .mcaddon sem sobrescrita silenciosa.
- [x] Motor de downloads assíncrono com retomada e SHA-256 opcional.
- [x] Limite padrão de duas transferências simultâneas e fila de progresso limitada.
- [ ] Corrigir e testar todos os avisos e problemas de interface.
- [x] Criar diagnóstico Android somente leitura: CPU, virtualização, Binder/BinderFS, sessão gráfica, GPU, RAM, disco e ferramentas disponíveis.
- [ ] Avaliar o ACL como primeiro candidato leve; confirmar Wayland, Binder/IPC, bibliotecas nativas e compatibilidade real do Bedrock.\n- [ ] Definir a matriz de compatibilidade e escolher o primeiro backend somente após testes reais.
- [ ] Criar a interface modular do Android Runtime Manager e testes com backend simulado.
- [ ] Implementar preparação/instalação do backend por fontes oficiais, com consentimento e sem alterações silenciosas no sistema.
- [ ] Implementar inicialização sob demanda, abertura do Minecraft, monitoramento do processo e encerramento limpo.
- [ ] Documentar autenticação e instalação do Minecraft pelo Google Play oficial; não armazenar senha Google.
- [ ] Testar em mais de uma distribuição Linux e em sessões Wayland/X11 compatíveis.

## Fase 2 — Recursos opcionais de servidor

Só iniciar depois que o fluxo principal do launcher estiver estável.

- [ ] Permitir download sob demanda do Bedrock Dedicated Server oficial.
- [ ] Deixar o usuário escolher a pasta de instalação e a pasta dos mundos.
- [ ] Não baixar nem iniciar o servidor automaticamente.
- [ ] Oferecer iniciar, parar e consultar o estado do processo.
- [ ] Permitir remover os binários do servidor sem apagar mundos por padrão.
- [ ] Mostrar claramente que o computador precisa permanecer ligado para hospedar.
- [ ] Documentar requisitos de rede e segurança; não configurar exposição pública automaticamente.

## Fase 3 — MineHub (site)

Projeto separado, integrado ao launcher por links e metadados.

- [ ] Criar um catálogo de complementos, ferramentas e servidores.
- [ ] Identificar claramente a origem, versão, edição e compatibilidade de cada arquivo.
- [ ] Publicar arquivos apenas quando houver permissão de redistribuição.
- [ ] Exibir hashes e verificações de integridade quando disponíveis.
- [ ] Permitir que o usuário escolha baixar e abrir o arquivo no MineLaucher.
- [ ] Não incluir downloads do catálogo no instalador principal do launcher.

## Princípios de implementação

1. **Sob demanda:** Android, downloads e serviços opcionais só iniciam quando solicitados.
2. **Processos separados:** a interface não deve carregar ou bloquear com o runtime Android.
3. **Sem processos ocultos:** encerrar apenas os processos criados pela sessão do MineLaucher.
4. **Dados preservados:** desinstalar ferramentas não deve apagar mundos ou arquivos pessoais sem confirmação explícita.
5. **Fontes autorizadas:** não contornar autenticação, licenças, DRM ou controles de distribuição.
6. **Estado honesto:** distinguir recursos implementados, em teste e planejados.
7. **Testes antes de declarar pronto:** executar compilação e testes automatizados; validar manualmente os fluxos que dependem de kernel, GPU e runtime real.

## Fora do escopo imediato

O MineHub e o gerenciamento de servidores não devem atrasar a conclusão do launcher principal. A prioridade é compatibilidade Android, inicialização e encerramento confiáveis, instalação oficial do jogo e estabilidade no Linux.