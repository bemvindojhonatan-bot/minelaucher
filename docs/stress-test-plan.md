# Coleta de diagnóstico para testes de estresse

O script `scripts/collect-stress-diagnostics.sh` cria um retrato somente leitura do Linux enquanto o Minecraft está aberto.

## Executar

Na raiz do repositório:

```bash
chmod +x scripts/collect-stress-diagnostics.sh
./scripts/collect-stress-diagnostics.sh
```

O relatório é gravado em `/tmp/minelaucher-stress-AAAAmmdd-HHMMSS.txt` e também aparece no terminal. Não precisa de `sudo`.

## O que coleta

- Títulos, posições e PIDs das janelas quando `wmctrl` ou `xwininfo` estiver disponível.
- Processos com maior uso de CPU, memória residente e tempo de execução.
- Processos relacionados a Minecraft, Bedrock, mcpelauncher, Waydroid e Android Emulator.
- RAM disponível, carga do sistema e modelo da CPU.
- GPU/driver PCI, resumo OpenGL e resumo Vulkan quando as ferramentas já estiverem instaladas.

O script não instala ferramentas, não altera configurações, não inicia nem encerra processos e não lê variáveis de ambiente completas. A presença de um processo ou executável não prova compatibilidade com uma versão específica do Minecraft.

## Protocolo de teste recomendado

Faça três capturas no mesmo mundo e, se possível, no mesmo local:

1. **Base:** jogo aberto, sem multidões/addons adicionais e com gráficos normais.
2. **Carga de entidades:** cenário com aldeões/zumbis e addons de gameplay.
3. **Carga gráfica:** mesmos cenários, mas com efeitos visuais mais pesados.

Anote manualmente, para cada captura, o FPS e o frame time mostrados pelo jogo, a distância de renderização, os efeitos ativados e se houve travamento. Não compare medições feitas em locais ou configurações muito diferentes.

## Limites

O relatório é um instantâneo, não um monitor contínuo. Ele não mede FPS do jogo nem identifica sozinho a causa de uma queda. O frame time do Minecraft deve ser interpretado separadamente: aproximadamente 16,7 ms por quadro corresponde a 60 FPS; 33,3 ms corresponde a 30 FPS. Valores de memória e CPU são amostras no momento da execução.
