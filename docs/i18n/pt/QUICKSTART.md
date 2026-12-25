---
title: "Início rápido"
description: "Cinco passos para copiar e colar, do primeiro scan a uma baseline no CI. Você precisa do Node.js 22 ou mais recente e de um repositório para analisar. Todos os comandos rodam localmente; nada é enviado."
source_sha256: 545aa7aca71dbe5aebecfbf502ae06272ca1e9a48abcd674ba0eef17fb59a8cc
---

# Início rápido

Cinco passos para copiar e colar, do primeiro scan a uma baseline no CI. Você precisa do Node.js 22 ou mais recente e de um repositório para analisar. Todos os comandos rodam localmente; nada é enviado.

> [!NOTE]
> Os scans rodam localmente e não enviam nada. O `npx` pode baixar o Offing e suas dependências antes de o scan começar.

## 1. Execute o Offing sem configuração

No diretório que você quer analisar:

```bash
npx --yes @velella/offing
```

Nenhum subcomando é necessário. O Offing analisa o diretório atual e exibe os principais achados e os próximos prazos de ciclo de vida. Após a instalação, ele lê arquivos do repositório, como manifestos, lockfiles, workflows e arquivos-fonte, além dos dados locais de ciclo de vida do Ebb. A primeira execução nunca faz perguntas, grava arquivos ou usa a rede. Se o histórico do Git não estiver disponível, ele ainda analisa os arquivos no disco. Para o relatório completo com IDs dos achados, substitutos e evidências, execute `npx --yes @velella/offing scan .`. Use `npx --yes @velella/offing --json` para a previsão estruturada sem as dicas de próximos passos.

Se a primeira onda do Autopilot tiver codemods offline confirmados, a previsão termina com a contagem deles. Execute `npx --yes @velella/offing autopilot . --dry-run --wave 0` para ver quais achados têm uma edição determinística disponível. A prévia usa os arquivos atuais, sem aplicar patches nem executar testes. Se a onda não tiver correções offline, a previsão informa que não há nada para o Autopilot corrigir e omite o comando de prévia.

A invocação sem subcomando requer o Offing 0.1.2 ou posterior. Use um checkout do Offing para experimentá-la antes do lançamento.

### Experimente a demonstração

Em um checkout do [Offing](https://github.com/velella-sh/offing), execute:

```bash
npm ci
npm run example --silent -- demo --as-of 2026-10-25
```

O executor de exemplos copia a demonstração para um diretório temporário e executa o Offing ali sem subcomando. A data fixa torna a saída reproduzível:

```text
Weather: clear
Forecast: 2026-10-25 to 2027-10-25
Lifecycle findings: 5; upcoming deadlines: 0; no data: 0.
  HIGH Unsupported actions/checkout runtime (.github/workflows/ci.yml:9)
  MEDIUM Node.js 18 is end-of-life (package.json:5)
  MEDIUM Node.js 19 is end-of-life (package.json:5)
Git history is not available; Offing scanned the files on disk.

Next: offing forecast
Next: offing init --hooks
Next: offing init --agents (add agent guard instructions)
```

### Tamanho do primeiro download

No macOS arm64 com Node.js 22.23.1 e npm 10.9.8, uma instalação via `npx` com cache limpo do `@velella/offing@0.1.1` publicado baixou **5,208,351 bytes compactados** (cerca de 5.21 MB) em 12 tarballs de pacotes, incluindo dependências. Isso exclui metadados do registro e a sobrecarga do protocolo; o tamanho exato pode variar conforme a plataforma e as versões das dependências. Para medir novamente a partir do checkout do Offing, execute `npm run benchmark:first-run -- --npx-size`.

### Tempo até a primeira previsão

Um dry run de release hospedado instalou o candidato `velella-offing-0.1.1.tgz` do commit `b2597c58488f` contra snapshots fixados do Koa, do Sample Project e do Bubble Tea. Cada uma das 18 amostras usou um cache npm novo. O candidato veio de um tarball local, portanto o intervalo de download de tarballs mede suas dependências do registro. O relatório também registra a fase completa de instalação do npm, que inclui os downloads, e o tempo entre o fim da instalação e a primeira previsão. [Evidência de tempos do candidato](https://github.com/velella-sh/offing/actions/runs/47486225925)

| Runner hospedado | Node.js 22.23.5 | Node.js 24.22.3 |
| --- | ---: | ---: |
| Linux x64 | 1.827–3.242 s | 2.473–3.047 s |
| macOS arm64 | 4.417–5.481 s | 4.145–5.283 s |
| Windows x64 | 6.079–7.797 s | 7.131–8.078 s |

Todas as 18 amostras ficaram dentro do orçamento de 10 segundos neste dry run. O mesmo gate mantém os tempos quando uma amostra estoura o limite, como ocorreu em uma execução anterior no Windows com Node.js 22. [Evidência de tempos anterior](https://github.com/velella-sh/offing/actions/runs/46086052323)

O benchmark semanal instala uma versão publicada exata a partir do npm, portanto seu intervalo de download de tarballs também cobre o próprio Offing. O `@velella/offing@0.1.1` publicado foi instalado em cinco pares de runners, mas sua invocação sem subcomando não exibiu nenhuma previsão. O job de Node.js 24 no macOS foi cancelado. O orçamento publicado para a primeira previsão continua não verificado. [Evidência de tempos da 0.1.1 publicada](https://github.com/velella-sh/offing/actions/runs/46466927361) · [Execuções semanais do First minute](https://github.com/velella-sh/offing/actions/workflows/first-minute.yml)

## 2. Verifique uma dependência antes de adicioná-la

```bash
npx @velella/ebb check pkg:npm/request@2.88.2
```

O [Ebb](https://velella.sh/ebb/) responde a isso: o comando exibe o problema de ciclo de vida, o substituto e a evidência. Ele sai com `1` quando o pacote está descontinuado ou pior (`--fail-on`), e com `0` caso contrário. `no-data` significa que o Ebb não tem regra para o pacote, e não que ele é seguro.

## 3. Leia a evidência de um achado

Escolha um achado com suporte no scan completo. Para revisar sua fonte e o contexto de
migração, fazer uma edição local e verificar o resultado antes de configurar o CI, siga
[Verificar uma edição local](../../RECEIPTS.md#verify-one-local-edit). A receita usa a CLI
instalada e mantém a evidência fora do seu checkout. Se o scan não tiver nenhum achado
com suporte que você possa resolver, pare aqui.

## 4. Adicione a verificação ao CI

Crie `.github/workflows/offing.yml`:

```yaml
name: Offing

on:
  pull_request:

permissions:
  contents: read

jobs:
  scan:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: velella-sh/offing@v0.1.1
        with:
          fail-on-severity: high
```

A action anota o pull request, pode enviar SARIF para o code scanning e faz o job falhar diante de um achado na severidade escolhida ou acima dela. Veja o [guia da GitHub Action](../../GITHUB_ACTION.md) para entradas, permissões e artefatos.

## 5. Adicione uma baseline

Aceite os achados que você já conhece e passe a reportar apenas novas regressões:

```bash
npx @velella/offing baseline .
npx @velella/offing scan . --baseline .offing-baseline.json
```

Faça commit de `.offing-baseline.json`. A action lê o mesmo arquivo com `baseline: .offing-baseline.json`.

## Próximos passos

- [Instale o Offing por qualquer canal](../../INSTALL.md)
- [Use-o com um agente](../../AGENT_SKILLS.md) por meio do Agent Skill ou do [servidor MCP local](../../MCP.md)
- [Regras de ciclo de vida](../../RULES.md) e a [política de evidências](../../../CONTRIBUTING.md#evidence-policy)
- [Contribua](../../../CONTRIBUTING.md)
