---
title: Offing
description: Escáner local de fin de vida y obsolescencia para tu repositorio.
source_sha256: 353cb144550cac4db9adbce21757b6b28cbc9857a8ce316d005a803fdec6b016
---

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/velella-sh/offing/main/.github/assets/mark-night.svg"><img src="https://raw.githubusercontent.com/velella-sh/offing/main/.github/assets/mark-day.svg" width="96" height="96" alt="Offing"></picture></p>
<h1 align="center">Offing</h1>
<p align="center"><strong>Mira lo que se avecina. Arréglalo antes de que llegue.</strong><br>Escáner local de fin de vida y obsolescencia para tu repositorio.</p>

<p align="center"><a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/velella-sh/offing/ci.yml?branch=main&label=CI&logo=github&logoColor=white&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="Cobertura" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fvelella-sh%2Foffing%2Fbadges%2Fcoverage.json&labelColor=1F1F28&style=flat"></a>
  <a href="https://www.npmjs.com/package/@velella/offing"><img alt="npm" src="https://img.shields.io/npm/v/@velella/offing?logo=npm&logoColor=white&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/offing/blob/main/LICENSE"><img alt="Licencia: Apache-2.0" src="https://img.shields.io/github/license/velella-sh/offing?labelColor=1F1F28&color=6A5590&style=flat"></a>
  <!-- <a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="Offing" src="https://raw.githubusercontent.com/velella-sh/offing/badges/offing-badge.svg"></a> -->
  <a href="https://securityscorecards.dev/viewer/?uri=github.com/velella-sh/offing"><img alt="OpenSSF Scorecard" src="https://img.shields.io/ossf-scorecard/github.com/velella-sh/offing?label=openssf%20scorecard&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/ebb"><img alt="Datos de EOL de Ebb" src="https://raw.githubusercontent.com/velella-sh/offing/main/brand/badges/eol-data-by-ebb.svg"></a>
  <!-- <a href="https://skills.sh/velella-sh/offing/offing"><img alt="skills.sh" src="https://skills.sh/b/velella-sh/offing"></a></p> -->

**Tres tareas:** encontrar lo que se acaba, corregirlo y frenar nuevas obsolescencias.

| Tarea | Ejecuta |
| --- | --- |
| Encontrar lo que llega al fin de su vida útil | `npx @velella/offing scan .` |
| Previsualizar la corrección sin escribir nada | `npx @velella/offing fix . --dry-run` |
| Detener un paquete obsoleto antes de instalarlo | `npx @velella/offing guard npm install <package>` |

<p align="center"><img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/assets/demos/hero.gif" width="900" alt="Grabación de terminal: npx @velella/offing scan . informa del paquete obsoleto request y de un rango de Node.js al final de su vida con archivo, línea, reemplazo y fuentes; después offing fix . --dry-run muestra una vista previa del parche"></p>

<p align="center"><a href="https://github.com/velella-sh/offing#readme">English</a> · <a href="https://velella.sh/offing/i18n/zh/">中文</a> · <a href="https://velella.sh/offing/i18n/ja/">日本語</a> · <a href="https://velella.sh/offing/i18n/es/">Español</a> · <a href="https://velella.sh/offing/i18n/pt/">Português</a> · <a href="https://velella.sh/offing/i18n/fa/">فارسی</a></p>

**Los escáneres de vulnerabilidades te dicen qué es explotable hoy. Offing te dice qué dejará de funcionar después.**

Los entornos de ejecución, los paquetes y las GitHub Actions reciben fechas de fin de vida y avisos de obsolescencia. Nadie lee esos avisos, así que la primera señal es una ejecución de CI en rojo el día límite. Offing lee tu repositorio, encuentra cada dependencia con fecha límite y señala el archivo y la línea exactos con la fecha, la fuente y el reemplazo.

- **Local primero.** Escanea tu copia de trabajo. Tu código no sale de tu máquina.
- **Pruebas, no suposiciones.** Cada hallazgo cita su fuente e indica cuán fiable es la coincidencia.
- **Pensado también para agentes.** Un agente de programación puede comprobar un paquete antes de añadirlo, y así deja de sugerir `request` el año en que desapareció.

## Pruébalo ahora

Necesita Node.js 22 o posterior y una copia de trabajo de Git. Sin instalación, sin cuenta, sin configuración.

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

Después, previsualiza la corrección sin escribir nada: `npx --yes @velella/offing fix . --dry-run`. ¿Quieres la vista de calendario? `npx --yes @velella/offing forecast .` enumera, mes a mes, lo que termina en los próximos doce meses.

## Dónde encaja

| Quieres                                                  | Ejecuta                                                                                                                                                                                                       |
| -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Ver qué está terminando en este repositorio              | `npx @velella/offing scan .`                                                                                                                                                                                  |
| Ver qué termina en los próximos doce meses               | `npx @velella/offing forecast .`                                                                                                                                                                              |
| Comprobar una dependencia antes de añadirla              | `npx @velella/ebb check pkg:npm/request@2.88.2`                                                                                                                                                            |
| Frenar el código obsoleto antes de hacer push            | `npx @velella/offing init --hooks --dry-run` muestra una vista previa del hook de Git                                                                                                                         |
| Controlar cada pull request                              | la [GitHub Action](https://velella.sh/offing/GITHUB_ACTION/) de abajo                                                                                                                                         |
| Mantener honesto a tu agente de programación             | `npx skills add velella-sh/offing` ([Agent Skill](https://velella.sh/offing/AGENT_SKILLS/)) o el [servidor MCP local](https://velella.sh/offing/MCP/) (también [`llms.txt`](https://velella.sh/offing/llms.txt)) |

Añádelo a CI:

```yaml
- uses: actions/checkout@v7
- uses: velella-sh/offing@v0.1.5
```

Comenta una sola vez en la pull request y actualiza el comentario con cada push.

## Qué lee

Node.js y npm, Python, Go, Rust, GitHub Actions y más. Consulta [Ecosistemas](https://velella.sh/offing/ECOSYSTEMS/) para ver cada archivo que lee y lo que informa, y la [matriz de compatibilidad](https://velella.sh/offing/COMPATIBILITY/#ecosystem-coverage) para saber hasta qué profundidad llega cada uno.

Los datos de ciclo de vida proceden de [Ebb](https://github.com/velella-sh/ebb), un conjunto de datos abierto, y están firmados y versionados para que un escaneo sea reproducible. Esta versión incluye la versión de datos de Ebb `0.3.1` ([notas de la versión](https://github.com/velella-sh/ebb/releases/tag/v0.3.1)).

## Demos

Grabadas con la CLI publicada. Las grabaciones de agentes y bots son reproducciones: no hay ningún modelo ni host de agentes en ejecución.

<details>
<summary>Proteger la instalación de un paquete</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/guard.gif" width="900" alt="Grabación de terminal: offing guard se niega a instalar el paquete obsoleto request y nombra el reemplazo">

</details>

<details>
<summary>Pronosticar una Fleet de repositorios</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/fleet.gif" width="900" alt="Grabación de terminal: offing forecast lee una captura de Fleet guardada de 20 repositorios y agrupa los plazos de Node.js 18 por propietario">

</details>

<details>
<summary>Encontrar divergencias del entorno de ejecución</summary>

[Frente a producción](../../DRIFT.md#production-drift): `offing drift . --inventory lambda.json`

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/drift.gif" width="900" alt="Grabación de terminal: offing drift enumera cada versión fijada de Node.js y Python de un repositorio y muestra que seleccionan las versiones 18 y 22">

</details>

<details>
<summary>Rastrear el linaje de imágenes de contenedor</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/lineage.gif" width="900" alt="Grabación de terminal: offing lineage rastrea la base de cada imagen de contenedor y marca las que han llegado al final de su vida">

</details>

<details>
<summary>Rescatar flujos de trabajo de GitHub Actions</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/actions-rescue.gif" width="900" alt="Grabación de terminal: offing fix --actions --dry-run muestra una vista previa de nuevas versiones de acciones, una nueva imagen de job y un reemplazo para set-output">

</details>

<details>
<summary>El bot de migración semanal (reproducción grabada)</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/eol-bot.gif" width="900" alt="Grabación de terminal: una reproducción grabada de autopilot migra un proyecto de ejemplo y ejecuta sus pruebas, sin ningún modelo">

</details>

<details>
<summary>Panel de la organización</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/org-dashboard.gif" width="900" alt="Grabación de terminal: offing org-dashboard exporta los datos del panel a partir de una grabación de Fleet de ejemplo">

</details>

<details>
<summary>Actualización bajo demanda</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/upgrade-on-demand.gif" width="900" alt="Grabación de terminal: offing upgrade nodejs 24 --dry-run muestra una vista previa de las versiones fijadas que cambian">

</details>

<details>
<summary>Reproducción de un hook de agente para Claude Code</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-claude-code.gif" width="900" alt="Grabación de terminal: una carga útil reproducida de un hook de Claude Code informa de jade y devuelve un comando de corrección">

</details>

<details>
<summary>Reproducción de un hook de agente para Codex</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-codex.gif" width="900" alt="Grabación de terminal: una carga útil reproducida de un hook de Codex informa de jade y devuelve un comando de corrección">

</details>

<details>
<summary>Reproducción de un hook de agente para Cursor</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-cursor.gif" width="900" alt="Grabación de terminal: una carga útil reproducida de un hook de Cursor informa de jade y devuelve un comando de corrección">

</details>

## ¿Funciona?

- [Offing midió 50 de 60 repositorios fijados, y la validación de flujos de trabajo se mantuvo en verde en los 45 casos del corrector de GitHub Actions.](https://velella.sh/offing/fix-evals/) [Informe sin procesar de la ejecución](https://github.com/velella-sh/offing/blob/main/benchmarks/fix-evals/results/2026-11-28/report.json).
- [El estudio State of EOL 2027 analizó 1,000 de 1,000 repositorios públicos fijados de GitHub y encontró al menos un entorno de ejecución que había superado su fin de vida en 383 de los 1,000 escaneos correctos.](https://velella.sh/offing/reports/state-of-eol-2027/#lifecycle-findings)

En qué se diferencia de las herramientas que ya usas: [Renovate](https://velella.sh/offing/compare/renovate/), [Dependabot](https://velella.sh/offing/compare/dependabot/), [endoflife.date](https://velella.sh/offing/compare/endoflife-date/), [HeroDevs](https://velella.sh/offing/compare/herodevs/) y [xeol](https://velella.sh/offing/compare/xeol/). La [visión general de la comparación](https://velella.sh/offing/compare/) contiene las mediciones.

## Para profundizar

- [Inicio rápido](https://velella.sh/offing/i18n/es/QUICKSTART/): primer escaneo, líneas base y adopción de Offing en un repositorio que ya tiene hallazgos.
- [Demos](https://velella.sh/offing/DEMO/): grabaciones de la protección de dependencias, vistas previas de correcciones, líneas base y pronósticos.
- [Guía de uso](https://velella.sh/offing/USAGE/) y [referencia de la CLI](https://velella.sh/offing/CLI/).
- [Autopilot](https://velella.sh/offing/launch/let-autopilot-do-the-upgrade/), [Fleet](https://velella.sh/offing/FLEET/) y [Campaigns](https://velella.sh/offing/CAMPAIGNS/) para actualizaciones en muchos repositorios.
- [Hoja de ruta](https://velella.sh/offing/ROADMAP/), [arquitectura](https://velella.sh/offing/ARCHITECTURE/) y [validación](https://velella.sh/offing/VALIDATION/).

Si Offing detecta algo antes de que rompa tu compilación, una estrella ayuda a que otras personas lo encuentren. [Preguntas e incidencias](https://github.com/velella-sh/offing/issues) · [Seguridad](https://github.com/velella-sh/offing/blob/main/SECURITY.md) · [Contribuir](https://github.com/velella-sh/offing/blob/main/CONTRIBUTING.md)

## Licencia y marca

El código fuente de Offing se distribuye bajo la [Apache License 2.0](https://github.com/velella-sh/offing/blob/main/LICENSE). Los datos de ciclo de vida que lee proceden de [Ebb](https://github.com/velella-sh/ebb) (`@velella/ebb`): el código bajo la [MIT License](https://github.com/velella-sh/ebb/blob/main/LICENSE), el conjunto de datos bajo [CC BY 4.0](https://github.com/velella-sh/ebb/blob/main/LICENSE-DATA), y la atribución en [`ATTRIBUTION.md`](https://github.com/velella-sh/ebb/blob/main/ATTRIBUTION.md). El nombre y el logotipo de Offing y los archivos de [`brand/`](https://github.com/velella-sh/offing/tree/main/brand) son recursos de marca propietarios sujetos a [condiciones de recursos de marca](https://github.com/velella-sh/offing/blob/main/brand/LICENSE.md) independientes.
