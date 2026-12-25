---
title: Offing
description: Scanner local de fim de vida e depreciação para o seu repositório.
source_sha256: 353cb144550cac4db9adbce21757b6b28cbc9857a8ce316d005a803fdec6b016
---

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/velella-sh/offing/main/.github/assets/mark-night.svg"><img src="https://raw.githubusercontent.com/velella-sh/offing/main/.github/assets/mark-day.svg" width="96" height="96" alt="Offing"></picture></p>
<h1 align="center">Offing</h1>
<p align="center"><strong>Veja o que vem pela frente. Corrija antes que chegue.</strong><br>Scanner local de fim de vida e depreciação para o seu repositório.</p>

<p align="center"><a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/velella-sh/offing/ci.yml?branch=main&label=CI&logo=github&logoColor=white&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="Cobertura" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fvelella-sh%2Foffing%2Fbadges%2Fcoverage.json&labelColor=1F1F28&style=flat"></a>
  <a href="https://www.npmjs.com/package/@velella/offing"><img alt="npm" src="https://img.shields.io/npm/v/@velella/offing?logo=npm&logoColor=white&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/offing/blob/main/LICENSE"><img alt="Licença: Apache-2.0" src="https://img.shields.io/github/license/velella-sh/offing?labelColor=1F1F28&color=6A5590&style=flat"></a>
  <!-- <a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="Offing" src="https://raw.githubusercontent.com/velella-sh/offing/badges/offing-badge.svg"></a> -->
  <a href="https://securityscorecards.dev/viewer/?uri=github.com/velella-sh/offing"><img alt="OpenSSF Scorecard" src="https://img.shields.io/ossf-scorecard/github.com/velella-sh/offing?label=openssf%20scorecard&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/ebb"><img alt="Dados de EOL por Ebb" src="https://raw.githubusercontent.com/velella-sh/offing/main/brand/badges/eol-data-by-ebb.svg"></a>
  <!-- <a href="https://skills.sh/velella-sh/offing/offing"><img alt="skills.sh" src="https://skills.sh/b/velella-sh/offing"></a></p> -->

**Três tarefas:** encontrar o que está acabando, corrigir e barrar novas descontinuações.

| Tarefa | Execute |
| --- | --- |
| Encontrar o que chega ao fim da vida útil | `npx @velella/offing scan .` |
| Pré-visualizar a correção sem escrever nada | `npx @velella/offing fix . --dry-run` |
| Bloquear um pacote descontinuado antes da instalação | `npx @velella/offing guard npm install <package>` |

<p align="center"><img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/assets/demos/hero.gif" width="900" alt="Gravação de terminal: npx @velella/offing scan . reporta o pacote depreciado request e uma faixa de Node.js em fim de vida com arquivo, linha, substituto e fontes; em seguida offing fix . --dry-run mostra a prévia do patch"></p>

<p align="center"><a href="https://github.com/velella-sh/offing#readme">English</a> · <a href="https://velella.sh/offing/i18n/zh/">中文</a> · <a href="https://velella.sh/offing/i18n/ja/">日本語</a> · <a href="https://velella.sh/offing/i18n/es/">Español</a> · <a href="https://velella.sh/offing/i18n/pt/">Português</a> · <a href="https://velella.sh/offing/i18n/fa/">فارسی</a></p>

**Scanners de vulnerabilidades dizem o que pode ser explorado hoje. O Offing diz o que vai parar de funcionar em seguida.**

Runtimes, pacotes e GitHub Actions recebem datas de fim de vida e avisos de depreciação. Ninguém lê esses avisos, então o primeiro sinal é uma execução de CI vermelha no dia do prazo. O Offing lê o seu repositório, encontra cada dependência com prazo e aponta o arquivo e a linha exatos, com a data, a fonte e o substituto.

- **Local em primeiro lugar.** Ele analisa o seu checkout. Seu código não sai da sua máquina.
- **Evidências, não palpites.** Cada achado cita sua fonte e informa o grau de confiança da correspondência.
- **Feito também para agentes.** Um agente de código pode verificar um pacote antes de adicioná-lo, e assim deixa de sugerir `request` no ano em que ele deixou de existir.

## Experimente agora

Requer Node.js 22 ou mais recente e um checkout Git. Sem instalação, sem conta, sem configuração.

```bash
npx --yes @velella/offing scan .
```

```text
Found 5 lifecycle risks. The most urgent:
  HIGH Unsupported actions/checkout runtime (.github/workflows/ci.yml:9)
  MEDIUM Node.js 18 is end-of-life (package.json:5)
  MEDIUM Node.js 19 is end-of-life (package.json:5)
  …and 2 more below.

HIGH request is deprecated
package.json:8
Confidence: range
request is declared in dependencies as 2.88.2. The package is fully deprecated
and no new changes are expected.
Replacement: Native fetch or a maintained HTTP client
Deadline: 2020-02-11
Advisories: GHSA-p8p7-x288-28g6
Usage: src/client.js:1 — import request
Usage: src/client.js:4 — call request.get
Source: https://www.npmjs.com/package/request
```

Depois, veja a prévia da correção sem gravar nada: `npx --yes @velella/offing fix . --dry-run`. Quer a visão de calendário? `npx --yes @velella/offing forecast .` lista o que termina nos próximos doze meses, mês a mês.

## Onde ele se encaixa

| Você quer                                            | Execute                                                                                                                                                                                                          |
| ---------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Ver o que está chegando ao fim neste repositório     | `npx @velella/offing scan .`                                                                                                                                                                                     |
| Ver o que termina nos próximos doze meses            | `npx @velella/offing forecast .`                                                                                                                                                                                 |
| Verificar uma dependência antes de adicioná-la       | `npx @velella/ebb check pkg:npm/request@2.88.2`                                                                                                                                                               |
| Barrar código depreciado antes do push               | `npx @velella/offing init --hooks --dry-run` mostra a prévia do hook do Git                                                                                                                                      |
| Colocar um gate em cada pull request                 | a [GitHub Action](https://velella.sh/offing/GITHUB_ACTION/) abaixo                                                                                                                                               |
| Manter seu agente de código honesto                  | `npx skills add velella-sh/offing` ([Agent Skill](https://velella.sh/offing/AGENT_SKILLS/)) ou o [servidor MCP local](https://velella.sh/offing/MCP/) (também [`llms.txt`](https://velella.sh/offing/llms.txt)) |

Adicione ao CI:

```yaml
- uses: actions/checkout@v7
- uses: velella-sh/offing@v0.1.5
```

Ele comenta no pull request uma única vez e atualiza o comentário a cada push.

## O que ele lê

Node.js e npm, Python, Go, Rust, GitHub Actions e mais. Veja [Ecossistemas](https://velella.sh/offing/ECOSYSTEMS/) para conhecer cada arquivo que ele lê e o que reporta, e a [matriz de compatibilidade](https://velella.sh/offing/COMPATIBILITY/#ecosystem-coverage) para saber a profundidade de cada um.

Os dados de ciclo de vida vêm do [Ebb](https://github.com/velella-sh/ebb), um conjunto de dados aberto, assinado e versionado para que um scan seja reproduzível. Esta versão inclui os dados do Ebb na versão `0.3.1` ([notas de versão](https://github.com/velella-sh/ebb/releases/tag/v0.3.1)).

## Demonstrações

Gravadas a partir da CLI publicada. As gravações de agentes e bots são replays: nenhum modelo ou host de agente está em execução.

<details>
<summary>Proteger a instalação de um pacote</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/guard.gif" width="900" alt="Gravação de terminal: offing guard se recusa a instalar o pacote depreciado request e informa o substituto">

</details>

<details>
<summary>Prever uma Fleet de repositórios</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/fleet.gif" width="900" alt="Gravação de terminal: offing forecast lê uma captura salva de Fleet com 20 repositórios e agrupa os prazos do Node.js 18 por responsável">

</details>

<details>
<summary>Encontrar divergência de runtime</summary>

[Em relação à produção](../../DRIFT.md#production-drift): `offing drift . --inventory lambda.json`

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/drift.gif" width="900" alt="Gravação de terminal: offing drift lista cada versão fixada de Node.js e Python de um repositório e mostra que elas selecionam as versões 18 e 22">

</details>

<details>
<summary>Rastrear a linhagem de imagens de contêiner</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/lineage.gif" width="900" alt="Gravação de terminal: offing lineage rastreia a base de cada imagem de contêiner e marca as que estão em fim de vida">

</details>

<details>
<summary>Resgatar workflows do GitHub Actions</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/actions-rescue.gif" width="900" alt="Gravação de terminal: offing fix --actions --dry-run mostra a prévia de novas versões de actions, uma nova imagem de job e um substituto para set-output">

</details>

<details>
<summary>O bot semanal de migração (replay gravado)</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/eol-bot.gif" width="900" alt="Gravação de terminal: um replay gravado do autopilot migra um projeto de exemplo e executa seus testes, sem modelo">

</details>

<details>
<summary>Painel da organização</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/org-dashboard.gif" width="900" alt="Gravação de terminal: offing org-dashboard exporta os dados do painel a partir de uma gravação de Fleet de exemplo">

</details>

<details>
<summary>Atualização sob demanda</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/upgrade-on-demand.gif" width="900" alt="Gravação de terminal: offing upgrade nodejs 24 --dry-run mostra a prévia das versões fixadas alteradas">

</details>

<details>
<summary>Replay de hook de agente para Claude Code</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-claude-code.gif" width="900" alt="Gravação de terminal: um payload reproduzido de hook do Claude Code reporta jade e retorna um comando de correção">

</details>

<details>
<summary>Replay de hook de agente para Codex</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-codex.gif" width="900" alt="Gravação de terminal: um payload reproduzido de hook do Codex reporta jade e retorna um comando de correção">

</details>

<details>
<summary>Replay de hook de agente para Cursor</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-cursor.gif" width="900" alt="Gravação de terminal: um payload reproduzido de hook do Cursor reporta jade e retorna um comando de correção">

</details>

## Funciona mesmo?

- [O Offing mediu 50 de 60 repositórios fixados, e a validação de workflows permaneceu verde em todos os 45 casos do corretor de GitHub Actions.](https://velella.sh/offing/fix-evals/) [Relatório bruto da execução](https://github.com/velella-sh/offing/blob/main/benchmarks/fix-evals/results/2026-11-28/report.json).
- [O estudo State of EOL 2027 analisou 1,000 de 1,000 repositórios públicos fixados do GitHub e encontrou pelo menos um runtime após o fim de vida em 383 dos 1,000 scans bem-sucedidos.](https://velella.sh/offing/reports/state-of-eol-2027/#lifecycle-findings)

Como ele se diferencia de ferramentas que você já usa: [Renovate](https://velella.sh/offing/compare/renovate/), [Dependabot](https://velella.sh/offing/compare/dependabot/), [endoflife.date](https://velella.sh/offing/compare/endoflife-date/), [HeroDevs](https://velella.sh/offing/compare/herodevs/) e [xeol](https://velella.sh/offing/compare/xeol/). A [visão geral da comparação](https://velella.sh/offing/compare/) traz as medições.

## Vá além

- [Início rápido](https://velella.sh/offing/i18n/pt/QUICKSTART/): primeiro scan, baselines e adoção do Offing em um repositório que já tem achados.
- [Demonstrações](https://velella.sh/offing/DEMO/): gravações da proteção de dependências, prévias de correções, baselines e previsões.
- [Guia de uso](https://velella.sh/offing/USAGE/) e [referência da CLI](https://velella.sh/offing/CLI/).
- [Autopilot](https://velella.sh/offing/launch/let-autopilot-do-the-upgrade/), [Fleet](https://velella.sh/offing/FLEET/) e [Campaigns](https://velella.sh/offing/CAMPAIGNS/) para atualizações em muitos repositórios.
- [Roadmap](https://velella.sh/offing/ROADMAP/), [arquitetura](https://velella.sh/offing/ARCHITECTURE/) e [validação](https://velella.sh/offing/VALIDATION/).

Se o Offing pegar algo antes que quebre o seu build, uma estrela ajuda outras pessoas a encontrá-lo. [Perguntas e issues](https://github.com/velella-sh/offing/issues) · [Segurança](https://github.com/velella-sh/offing/blob/main/SECURITY.md) · [Como contribuir](https://github.com/velella-sh/offing/blob/main/CONTRIBUTING.md)

## Licença e marca

O código-fonte do Offing é licenciado sob a [Apache License 2.0](https://github.com/velella-sh/offing/blob/main/LICENSE). Os dados de ciclo de vida que ele lê vêm do [Ebb](https://github.com/velella-sh/ebb) (`@velella/ebb`): código sob a [MIT License](https://github.com/velella-sh/ebb/blob/main/LICENSE), conjunto de dados sob [CC BY 4.0](https://github.com/velella-sh/ebb/blob/main/LICENSE-DATA), atribuição em [`ATTRIBUTION.md`](https://github.com/velella-sh/ebb/blob/main/ATTRIBUTION.md). O nome Offing, o logotipo e os arquivos em [`brand/`](https://github.com/velella-sh/offing/tree/main/brand) são ativos de marca proprietários, sob [termos de ativos de marca](https://github.com/velella-sh/offing/blob/main/brand/LICENSE.md) separados.
