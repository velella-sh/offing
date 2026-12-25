---
title: "Inicio rápido"
description: "Cinco pasos para copiar y pegar, desde el primer escaneo hasta una línea base en CI. Necesitas Node.js 22 o posterior y un repositorio que escanear. Todos los comandos se ejecutan localmente; no se sube nada."
source_sha256: 545aa7aca71dbe5aebecfbf502ae06272ca1e9a48abcd674ba0eef17fb59a8cc
---

# Inicio rápido

Cinco pasos para copiar y pegar, desde el primer escaneo hasta una línea base en CI. Necesitas Node.js 22 o posterior y un repositorio que escanear. Todos los comandos se ejecutan localmente; no se sube nada.

> [!NOTE]
> Los escaneos se ejecutan localmente y no suben nada. `npx` puede descargar Offing y sus dependencias antes de que empiece el escaneo.

## 1. Ejecuta Offing sin configuración

Desde el directorio que quieres escanear:

```bash
npx --yes @velella/offing
```

No hace falta ningún subcomando. Offing escanea el directorio actual e imprime los principales hallazgos y los próximos plazos de ciclo de vida. Tras la instalación, lee archivos del repositorio como manifiestos, archivos de bloqueo, flujos de trabajo y archivos fuente, además de los datos locales de ciclo de vida de Ebb. La primera ejecución nunca pregunta nada, ni escribe archivos, ni usa la red. Si el historial de Git no está disponible, escanea igualmente los archivos en disco. Para obtener el informe completo con identificadores de hallazgos, reemplazos y pruebas, ejecuta `npx --yes @velella/offing scan .`. Usa `npx --yes @velella/offing --json` para obtener el pronóstico estructurado sin las sugerencias de siguientes pasos.

Si la primera oleada de Autopilot tiene codemods sin conexión confirmados, el pronóstico termina con su número. Ejecuta `npx --yes @velella/offing autopilot . --dry-run --wave 0` para ver qué hallazgos disponen de una edición determinista. La vista previa usa los archivos actuales sin aplicar parches ni ejecutar pruebas. Si la oleada no tiene correcciones sin conexión, el pronóstico indica que Autopilot no tiene nada que corregir y omite el comando de vista previa.

La invocación sin subcomando requiere Offing 0.1.2 o posterior. Usa una copia de trabajo de Offing para probarla antes de su publicación.

### Prueba la demo

Desde una copia de trabajo de [Offing](https://github.com/velella-sh/offing), ejecuta:

```bash
npm ci
npm run example --silent -- demo --as-of 2026-10-25
```

El ejecutor de ejemplos copia la demo en un directorio temporal y ejecuta allí Offing sin subcomando. La fecha fija hace que la salida sea reproducible:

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

### Tamaño de la primera descarga

En macOS arm64 con Node.js 22.23.1 y npm 10.9.8, una instalación con `npx` y caché limpia del paquete publicado `@velella/offing@0.1.1` descargó **5,208,351 bytes comprimidos** (unos 5.21 MB) en 12 tarballs de paquetes, incluidas las dependencias. Esto excluye los metadatos del registro y la sobrecarga del protocolo; el tamaño exacto puede variar según la plataforma y las versiones de las dependencias. Para volver a medirlo desde la copia de trabajo de Offing, ejecuta `npm run benchmark:first-run -- --npx-size`.

### Tiempo hasta el primer pronóstico

Un ensayo de publicación en runners alojados instaló la versión candidata `velella-offing-0.1.1.tgz` del commit `b2597c58488f` contra instantáneas fijadas de Koa, Sample Project y Bubble Tea. Cada una de las 18 muestras usó una caché de npm nueva. La candidata procedía de un tarball local, por lo que el intervalo de descarga de tarballs mide sus dependencias del registro. El informe también registra la fase completa de instalación de npm, que incluye las descargas, y el tiempo desde el final de la instalación hasta el primer pronóstico. [Pruebas de tiempos de la candidata](https://github.com/velella-sh/offing/actions/runs/47486225925)

| Runner alojado | Node.js 22.23.5 | Node.js 24.22.3 |
| --- | ---: | ---: |
| Linux x64 | 1.827–3.242 s | 2.473–3.047 s |
| macOS arm64 | 4.417–5.481 s | 4.145–5.283 s |
| Windows x64 | 6.079–7.797 s | 7.131–8.078 s |

Las 18 muestras cumplieron el presupuesto de 10 segundos en este ensayo. El mismo control conserva los tiempos cuando una muestra no lo cumple, como ocurrió en una ejecución anterior en Windows con Node.js 22. [Pruebas de tiempos anteriores](https://github.com/velella-sh/offing/actions/runs/46086052323)

El benchmark semanal instala desde npm una versión publicada exacta, por lo que su intervalo de descarga de tarballs también abarca el propio Offing. El paquete publicado `@velella/offing@0.1.1` se instaló en cinco pares de runners, pero su invocación sin subcomando no imprimió ningún pronóstico. El job de macOS con Node.js 24 se canceló. El presupuesto publicado para el primer pronóstico sigue sin verificarse. [Pruebas de tiempos de la 0.1.1 publicada](https://github.com/velella-sh/offing/actions/runs/46466927361) · [Ejecuciones semanales de First minute](https://github.com/velella-sh/offing/actions/workflows/first-minute.yml)

## 2. Comprueba una dependencia antes de añadirla

```bash
npx @velella/ebb check pkg:npm/request@2.88.2
```

[Ebb](https://velella.sh/ebb/) responde esta pregunta: el comando imprime el problema de ciclo de vida, el reemplazo y las pruebas. Sale con `1` cuando el paquete está obsoleto o peor (`--fail-on`) y con `0` en caso contrario. `no-data` significa que Ebb no tiene ninguna regla para el paquete, no que sea seguro.

## 3. Lee las pruebas de un hallazgo

Elige un hallazgo compatible del escaneo completo. Para revisar su fuente y el
contexto de migración, hacer una edición local y verificar el resultado antes de configurar CI, sigue
[Verificar una edición local](../../RECEIPTS.md#verify-one-local-edit). La receta usa la CLI
instalada y guarda sus pruebas fuera de tu copia de trabajo. Si el escaneo no tiene ningún
hallazgo compatible que puedas resolver, detente ahí.

## 4. Añade la comprobación a CI

Crea `.github/workflows/offing.yml`:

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

La acción anota la pull request, puede subir SARIF al escaneo de código y hace fallar el job ante un hallazgo de la gravedad elegida o superior. Consulta la [guía de la GitHub Action](../../GITHUB_ACTION.md) para ver las entradas, los permisos y los artefactos.

## 5. Añade una línea base

Acepta los hallazgos que ya conoces y, a partir de ahí, informa solo de las regresiones nuevas:

```bash
npx @velella/offing baseline .
npx @velella/offing scan . --baseline .offing-baseline.json
```

Haz commit de `.offing-baseline.json`. La acción lee el mismo archivo con `baseline: .offing-baseline.json`.

## Siguientes pasos

- [Instala Offing en cualquier canal](../../INSTALL.md)
- [Úsalo con un agente](../../AGENT_SKILLS.md) mediante la Agent Skill o el [servidor MCP local](../../MCP.md)
- [Reglas de ciclo de vida](../../RULES.md) y la [política de pruebas](../../../CONTRIBUTING.md#evidence-policy)
- [Contribuye](../../../CONTRIBUTING.md)
