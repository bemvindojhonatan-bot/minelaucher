# Avaliação técnica — Android Compatibility Layer (ACL)

## Resumo

O ACL é o primeiro candidato leve que o MineLaucher vai investigar. Ele não inicializa uma imagem Android completa nem usa uma VM ou container: executa bytecode DEX com uma build host do Android Runtime (ART), implementa partes do framework Android no Linux e traduz bibliotecas nativas ARM64 para x86-64 com LLVM.

**Status no MineLaucher: candidato experimental; não integrado, não instalado e não testado com Minecraft Bedrock.**

Projeto: https://github.com/reveny/Android-Compatibility-Layer

## Distribuição e comandos documentados

O README do ACL descreve um bundle Linux x86-64 com o runtime e recursos necessários. O exemplo de uso do bundle é:

```bash
tar xzf acl-0.1.0-linux-x86_64.tar.gz
cd acl-0.1.0-linux-x86_64
./bin/acl --help
./bin/acl caminho/para/app.apk
```

A CLI documentada também inclui `--install`, `--launch`, `--uninstall` e `--list`. O comando executável é fornecido dentro do bundle em `bin/acl`; não é um pacote Android nem uma ferramenta já presente no Debian por padrão.

Para compilar da fonte, o README lista Clang, CMake 3.28+, Ninja, LLVM 19+ com headers, FreeType, HarfBuzz, SQLite, libpng, libjpeg, libwebp, Wayland e libxkbcommon. O script de preparação também baixa/constrói componentes AOSP/ART. Portanto, compilar localmente pode consumir bastante espaço e tempo. A distribuição descrita é um bundle, não uma pequena biblioteca isolada.

## Situação do bundle publicado

A release pública consultada é a **v1.0.0**, publicada em 20/10/2026. O arquivo x86-64 tem 192.373.233 bytes (aproximadamente 183,5 MiB), acompanhado de checksum SHA-256.

**Não usar esse bundle como base de integração ainda.** A issue [#2](https://github.com/reveny/Android-Compatibility-Layer/issues/2) informa que o `framework.jar` da v1.0.0 não contém `android.os.BaseBundle`, causando falha de bootstrap em apps que fazem o cast de `Bundle` para `BaseBundle`. A issue indica que a correção chegou à branch `main` em 22/10/2026, dois dias depois da release, mas não havia uma nova release com o binário corrigido no momento desta avaliação.

Isso muda a estratégia: não baixar automaticamente a v1.0.0. Primeiro verificar se o mantenedor publica uma release corrigida; alternativamente, avaliar uma compilação da branch principal em ambiente isolado. Compilar da fonte envolve ART/AOSP e várias dependências, então não é um passo leve para o notebook.

- Release: https://github.com/reveny/Android-Compatibility-Layer/releases/tag/v1.0.0
- Issue de compatibilidade: https://github.com/reveny/Android-Compatibility-Layer/issues/2

## O que o projeto declara suportar

- Linux x86-64 com sessão Wayland.
- APKs com ABI arm64-v8a ou x86_64.
- Vulkan ou OpenGL ES.
- Instalação e execução de APKs, atividades, serviços, broadcasts, SQLite, áudio e entrada por toque.

O projeto se declara em estágio muito inicial e alerta que o suporte a aplicativos é limitado.

## Bloqueadores e riscos

O README do ACL lista como ausentes:

- Binder e IPC Android.
- SystemUI e interface de permissões.
- WebView e MediaCodec.
- Decodificação de vídeo por hardware.
- Suporte a bibliotecas ARM de 32 bits.
- Sensores, GPS, câmera e outros serviços.

A ausência de Binder/IPC é o maior risco inicial: componentes Android podem depender desses mecanismos. Não sabemos se o Minecraft Bedrock, seu fluxo de autenticação ou os componentes necessários do Google Play funcionarão sem eles. Abrir um APK simples não é evidência suficiente.

O ACL documenta apenas Wayland. O computador de desenvolvimento usa X11; portanto, seria necessário testar uma sessão Wayland aninhada ou uma sessão Wayland separada. Isso não exige instalar Waydroid.

## Compatibilidade observada no computador de desenvolvimento

| Item | Resultado observado |
|---|---|
| CPU | x86-64, Intel Core i5-4300M |
| GPU | Intel HD Graphics 4600 |
| OpenGL | 4.6 via Mesa, renderização acelerada detectada |
| Vulkan Intel | API 1.2.305; suporte Haswell incompleto |
| Sessão gráfica | X11 |
| Weston/Cage | Não encontrados no diagnóstico |
| RAM | Aproximadamente 7,5 GiB instalados |
| KVM | Dispositivo disponível; não é requisito documentado do ACL |

Esses dados são apenas inventário do host. Não comprovam compatibilidade do ACL nem desempenho do jogo. A versão OpenGL reportada não confirma, sozinha, que todos os recursos OpenGL ES exigidos pelo ACL estejam disponíveis.

## Plano de validação

1. Auditar licença, dependências, instruções de build e segurança do ACL.
2. Verificar se o ACL continua ativo e se há releases reproduzíveis; preferir o bundle oficial x86-64 para evitar compilar ART/AOSP no notebook.
3. Validar o caminho gráfico Wayland sem instalar ou iniciar Waydroid.
4. Compilar/testar o ACL em ambiente isolado, se os requisitos forem viáveis.
5. Executar primeiro um APK de teste não sensível e observar logs, serviços e bibliotecas exigidos.
6. Só então avaliar o Minecraft, usando instalação e autenticação oficiais, sem extrair APKs protegidos ou contornar licenças.
7. Se Binder/IPC ou serviços ausentes forem necessários, registrar o bloqueio e comparar outra arquitetura.

## Regras do MineLaucher

- ACL não será apresentado como funcional até passar pelos testes.
- Nenhum runtime será instalado automaticamente.
- Nenhuma senha Google será solicitada ou armazenada.
- O launcher não redistribuirá Minecraft nem imagens Android proprietárias.
- O runtime deve iniciar sob demanda e encerrar apenas os processos que a própria sessão iniciou.
- Waydroid permanece fora do caminho principal e só será reconsiderado após avaliação explícita das alternativas mais leves.

## Fontes

- ACL — README e lista de funcionalidades/limitações: https://github.com/reveny/Android-Compatibility-Layer
- Documentação Wayland do ACL: seção Supported e Building and Installation no README do projeto.
