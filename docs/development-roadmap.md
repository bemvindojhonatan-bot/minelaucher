# MineLaucher — roteiro de desenvolvimento

Este documento registra a ordem de implementação para manter o escopo do launcher claro. Ele não declara funcionalidades futuras como concluídas.

## Fase 1 — Launcher Linux

Prioridade atual.

- [ ] Concluir o fluxo de autenticação Microsoft pelos mecanismos oficiais aplicáveis.
- [ ] Validar acesso/licença antes de habilitar a execução do jogo.
- [ ] Implementar aquisição e instalação somente por fontes autorizadas.
- [x] Criar uma entrada tipada para artefatos verificados: exige HTTPS, destino absoluto e SHA-256 antes de gerar uma tarefa de download.
- [ ] Integrar o progresso do motor de downloads à interface GTK.
- [ ] Gerenciar versões fixadas de UMU/Proton, verificando integridade dos arquivos.
- [ ] Executar o jogo, acompanhar o processo e encerrar recursos corretamente.
- [ ] Testar em distribuições Linux suportadas e documentar limitações.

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

1. **Sob demanda:** downloads e serviços opcionais só são instalados quando o usuário solicita.
2. **Sem processos ocultos:** servidor e runtime devem encerrar quando não forem mais necessários.
3. **Dados preservados:** desinstalar ferramentas não deve apagar mundos ou arquivos pessoais sem confirmação explícita.
4. **Fontes autorizadas:** não contornar autenticação, licenças, DRM ou controles de distribuição.
5. **Estado honesto:** a interface e a documentação devem distinguir recursos implementados, em teste e planejados.
6. **Testes antes de declarar pronto:** executar formatação, compilação e testes automatizados; testar manualmente os fluxos que dependem do ambiente real.

## Fora do escopo imediato

O MineHub e o gerenciamento de servidores não devem atrasar a conclusão do launcher principal. A prioridade permanece autenticação legítima, instalação, execução e estabilidade do Minecraft no Linux.
