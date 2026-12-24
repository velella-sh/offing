// Spanish messages. The key is the English sentence; tests/i18n.test.ts keeps the keys complete.
export const es: Readonly<Record<string, string>> = {
  "Unknown language for --lang: {value} (expected {list}).":
    "Idioma desconocido para --lang: {value} (se esperaba {list}).",
  "Unknown command: {name}": "Comando desconocido: {name}",
  "print README markup for the published badge": "imprime el marcado README de la insignia publicada",
  "print shields.io endpoint JSON for the current scan": "imprime el JSON de endpoint de shields.io del escaneo actual",
  "export recorded campaign progress": "exporta el progreso registrado de la campaña",
  "preview a pinned migration": "previsualiza una migración fijada",
  "read recorded campaign state": "lee el estado registrado de la campaña",
  "replay approved checkouts": "reproduce los checkouts aprobados",
  "check a snippet from stdin, with optional project evidence":
    "comprueba un fragmento desde stdin, con evidencia opcional del proyecto",
  "Missing package URL, for example pkg:npm/request@2.88.2.":
    "Falta la package URL, por ejemplo pkg:npm/request@2.88.2.",
  "Unknown severity for --fail-on: {value} (expected none, {list}).":
    "Severidad desconocida para --fail-on: {value} (se esperaba none, {list}).",
  "print a shell completion script": "imprime un script de autocompletado para el shell",
  "live countdown to each dated deadline": "cuenta atrás en vivo hasta cada fecha límite",
  "print a dependabot.yml that groups updates for deprecated packages; does not write files":
    "imprime un dependabot.yml que agrupa actualizaciones de paquetes obsoletos; no escribe archivos",
  "findings a change introduced or fixed; exit 1 only when it introduced some":
    "hallazgos que un cambio introdujo o corrigió; sale con 1 solo si introdujo alguno",
  "report every runtime version a repository states and whether they agree":
    "informa cada versión de runtime que declara el repositorio y si coinciden",
  "report runtime versions that disagree, per runtime; never writes a file":
    "informa las versiones de runtime que difieren, por runtime; nunca escribe archivos",
  "report runtime versions that disagree; --align prints a patch and writes nothing":
    "informa las versiones de runtime que difieren; --align imprime un parche y no escribe nada",
  "code version, running version and gap per service; repeat --inventory for each export":
    "versión del código, versión en ejecución y diferencia por servicio; repita --inventory por cada exportación",
  "CLE 1.0 snapshots, one JSON document per line and component; skipped rules reported on stderr":
    "instantáneas CLE 1.0, un documento JSON por línea y componente; las reglas omitidas van a stderr",
  "developer-portal catalog: severity counts, next end-of-life date, and report link per scanned path":
    "catálogo para el portal de desarrolladores: recuento por severidad, próxima fecha de fin de vida y enlace al informe por ruta escaneada",
  "print patches for deterministic fixes; nothing is written":
    "imprime parches de correcciones deterministas; no se escribe nada",
  "apply the fixes on a local offing/fix branch and commit; never pushes":
    "aplica las correcciones en una rama local offing/fix y hace commit; nunca hace push",
  "play the fixes as a before-and-after view; nothing is written without --branch":
    "muestra las correcciones como un antes y después; sin --branch no se escribe nada",
  "also override transitive end-of-life npm packages; runs npm, pnpm or yarn and uses the network":
    "también sustituye paquetes npm transitivos sin soporte; ejecuta npm, pnpm o yarn y usa la red",
  "fix only the Kubernetes APIs removed by that cluster version":
    "corrige solo las API de Kubernetes eliminadas en esa versión del clúster",
  "only GitHub Actions workflows: actions, workflow commands, job images":
    "solo workflows de GitHub Actions: actions, comandos de workflow, imágenes de trabajos",
  "push the workflow fixes and open or update one pull request":
    "hace push de las correcciones de workflows y abre o actualiza un pull request",
  "move every version pin to one LTS or supported line":
    "mueve cada versión fijada a una misma línea LTS o con soporte",
  "scan pinned repository inputs": "escanea entradas fijadas del repositorio",
  "one workflow rescue pull request per repository": "un pull request de rescate de workflows por repositorio",
  "read public github/owner/repository@SHA pins across owners":
    "lee referencias públicas github/owner/repository@SHA de varios propietarios",
  "save private forecast evidence": "guarda evidencia privada de la previsión",
  "save private planning evidence": "guarda evidencia privada de planificación",
  "what reaches end of life next, by horizon": "qué llega a su fin de vida a continuación, por horizonte",
  "export the forecast as a calendar": "exporta la previsión como calendario",
  "one-screen summary: the mark beside ecosystems, findings, deadlines, and data age":
    "resumen de una pantalla: la marca junto a ecosistemas, hallazgos, fechas límite y antigüedad de los datos",
  "read one Agent Guard v1 JSON request from stdin": "lee de stdin una solicitud JSON de Agent Guard v1",
  "check the file an agent just wrote and answer in its hook protocol":
    "comprueba el archivo que un agente acaba de escribir y responde en su protocolo de hook",
  "supply cached lifecycle evidence at session start":
    "entrega evidencia de ciclo de vida en caché al iniciar la sesión",
  "ask what to set up; apply the defaults for CI, the pre-push hook, and agents":
    "pregunta qué configurar; aplica los valores por defecto para CI, el hook pre-push y los agentes",
  "detect agent host and write matching config":
    "detecta el host del agente y escribe la configuración correspondiente",
  "git pre-push hook; combine with --agents": "hook pre-push de git; combinable con --agents",
  "global config and pre-push hook for every repository":
    "configuración global y hook pre-push para todos los repositorios",
  "lifecycle of what a cloud or cluster export names; reads files only":
    "ciclo de vida de lo que nombra una exportación de nube o clúster; solo lee archivos",
  "trace container base images": "rastrea las imágenes base de contenedores",
  "support status, end-of-life date, and evidence for a product":
    "estado de soporte, fecha de fin de vida y evidencia de un producto",
  "create match/clean fixtures for a rule Ebb defines": "crea fixtures match/clean para una regla definida por Ebb",
  "export an organization dashboard": "exporta un panel de la organización",
  "migration waves from a scan; --wave prints one zero-based wave":
    "oleadas de migración a partir de un escaneo; --wave imprime una oleada (desde cero)",
  "shell prompt segment such as ⏳2, read from the scan cache only":
    "segmento para el prompt del shell como ⏳2, leído solo de la caché de escaneo",
  "what a change resolved, left, or introduced; never runs a command":
    "qué resolvió, dejó o introdujo un cambio; nunca ejecuta comandos",
  "print Renovate packageRules for replacements and runtime pins; does not edit config":
    "imprime packageRules de Renovate para reemplazos y versiones de runtime; no edita la configuración",
  "merge saved scan reports by product and owner; reads files only":
    "combina informes de escaneo guardados por producto y propietario; solo lee archivos",
  "check lifecycle rules for problems before CI does; exits 1 on any problem":
    "busca problemas en las reglas de ciclo de vida antes que CI; sale con 1 ante cualquier problema",
  "run a rule against tests/fixtures/<id>/match and clean; exits 1 on a failed fixture":
    "ejecuta una regla contra tests/fixtures/<id>/match y clean; sale con 1 si un fixture falla",
  '--data-version needs a version, for example 2026.10.01, or "bundled".':
    '--data-version necesita una versión, por ejemplo 2026.10.01, o "bundled".',
  "--kube-version needs a Kubernetes version such as 1.29.":
    "--kube-version necesita una versión de Kubernetes como 1.29.",
  "Unknown selector: {list}. Use an ecosystem or a rule-id prefix (for example npm.package.request).":
    "Selector desconocido: {list}. Use un ecosistema o un prefijo de ID de regla (por ejemplo npm.package.request).",
  "--all needs a directory of repositories and is only available for the scan command.":
    "--all necesita un directorio de repositorios y solo está disponible para el comando scan.",
  "--all is not available with --demo.": "--all no está disponible con --demo.",
  "--demo does not take a path argument.": "--demo no admite un argumento de ruta.",
  "--baseline and --write-status are not available with --demo.":
    "--baseline y --write-status no están disponibles con --demo.",
  "--as-of (or --today) must be a date (YYYY-MM-DD).": "--as-of (o --today) debe ser una fecha (YYYY-MM-DD).",
  "Missing finding ID.": "Falta el ID del hallazgo.",
  "--image-pull requires --image image:<ref>.": "--image-pull requiere --image image:<ref>.",
  "Failing because a baseline suppression has expired (--on-expired fail).":
    "Falla porque una supresión de la línea base ha caducado (--on-expired fail).",
  "--min-support-days must be a whole number of days (0 to 3650).":
    "--min-support-days debe ser un número entero de días (0 a 3650).",
  "--today must be a date (YYYY-MM-DD), --baseline-warn-days a whole number from 0 to 365, and --on-expired one of {list}.":
    "--today debe ser una fecha (YYYY-MM-DD), --baseline-warn-days un número entero de 0 a 365 y --on-expired uno de {list}.",
  "Finding not found: {id}": "No se encontró el hallazgo: {id}",
  "print enriched CycloneDX or SPDX JSON; leaves the input unchanged":
    "imprime JSON CycloneDX o SPDX enriquecido; no modifica la entrada",
  "scan an in-memory demo project that always has findings":
    "escanea un proyecto de demostración en memoria que siempre tiene hallazgos",
  "scan as the world will look on a date; --today is an alias":
    "escanea como se verá el mundo en una fecha; --today es un alias",
  "warn on lines whose support ends within n days": "avisa de las líneas cuyo soporte termina en n días",
  "report only the Kubernetes APIs removed by that cluster version":
    "informa solo las API de Kubernetes eliminadas en esa versión del clúster",
  "also list findings with no source usage": "lista también los hallazgos sin uso en el código",
  "browse findings and open them in $EDITOR; plain text when not a terminal":
    "explora los hallazgos y los abre en $EDITOR; texto plano si no es un terminal",
  "exit 1 when a finding is at or above the severity": "sale con 1 cuando un hallazgo alcanza o supera la severidad",
  "ignore paths or glob patterns during scan": "ignora rutas o patrones glob durante el escaneo",
  "keep only matching findings; repeatable": "conserva solo los hallazgos coincidentes; repetible",
  "drop matching findings; repeatable": "descarta los hallazgos coincidentes; repetible",
  "bypass the scan cache and re-scan all files fresh": "omite la caché y vuelve a escanear todos los archivos",
  "several projects, per-project and combined counts": "varios proyectos, con recuentos por proyecto y totales",
  "monorepo: report one workspace package": "monorepo: informa un paquete del workspace",
  "group findings by CODEOWNERS owner; files with no owner are listed as unowned":
    "agrupa los hallazgos por propietario de CODEOWNERS; los archivos sin propietario aparecen como unowned",
  "scan a CycloneDX, SPDX or Syft JSON SBOM": "escanea un SBOM JSON CycloneDX, SPDX o Syft",
  "fail when a supported deadline is within the lookahead":
    "falla cuando una fecha límite de soporte cae dentro del periodo de anticipación",
  "block ended or upcoming deadlines": "bloquea fechas límite vencidas o próximas",
  "apply an inherited fleet policy": "aplica una política de flota heredada",
  "scan a Linux container image": "escanea una imagen de contenedor Linux",
  "print a static SVG summary of findings, next end of life, and data age":
    "imprime un resumen SVG estático de hallazgos, próximo fin de vida y antigüedad de los datos",
  "month-by-month aging: files turn red as deadlines pass":
    "envejecimiento mes a mes: los archivos se ponen rojos al vencer las fechas",
  "dependencies whose declared support excludes the target runtime":
    "dependencias cuyo soporte declarado excluye el runtime de destino",
  "move a runtime, image or direct npm package to a version; --pr opens a pull request":
    "mueve un runtime, imagen o paquete npm directo a una versión; --pr abre un pull request",
  "check the installed release's files against its manifest and say what it cannot check offline":
    "comprueba los archivos de la versión instalada contra su manifiesto e indica lo que no puede verificar sin conexión",
  "check a pull request receipt, the same as offing proof verify":
    "comprueba un recibo de pull request, igual que offing proof verify",
  "register a project for the digest": "registra un proyecto para el resumen periódico",
  "re-scan registered projects, print only what changed":
    "vuelve a escanear los proyectos registrados e imprime solo lo que cambió",
  "ranked risk board across watched projects, with trend arrows":
    "tabla de riesgos ordenada de los proyectos vigilados, con flechas de tendencia",
  "year-in-review cards: fixed, introduced, net, oldest ended, top owners, next deadline":
    "tarjetas de resumen anual: corregidos, introducidos, neto, el vencido más antiguo, principales propietarios, próxima fecha límite",
  "Examples:": "Ejemplos:",
  "on unexpected failures, print the stack trace": "ante fallos inesperados, imprime la traza de pila",
  "language of messages; the default follows LANG": "idioma de los mensajes; por defecto según LANG",
  "Offing — local-first deprecation intelligence": "Offing — inteligencia de obsolescencia que prioriza lo local",
  "Usage:": "Uso:",
  "{low} to {high} hours, likely {likely}": "de {low} a {high} horas, probablemente {likely}",
  "Effort: {range}": "Esfuerzo: {range}",
  "because: {reasons}": "porque: {reasons}",
  "Next: {step}": "Siguiente: {step}",
  "Path does not exist: {path}": "La ruta no existe: {path}",
  "Pass an existing directory, or run the command from inside the repository.":
    "Indique un directorio existente o ejecute el comando desde dentro del repositorio.",
  "Not a directory: {path}": "No es un directorio: {path}",
  "Pass a repository directory, not a file.": "Indique un directorio de repositorio, no un archivo.",
  "Cannot read path: {path}": "No se puede leer la ruta: {path}",
  "Check permissions on that path, then retry.": "Revise los permisos de esa ruta y vuelva a intentarlo.",
  "Next: raise the limit with NODE_OPTIONS=--max-old-space-size=<megabytes>, or scan a smaller path.":
    "Siguiente: aumente el límite con NODE_OPTIONS=--max-old-space-size=<megabytes> o escanee una ruta más pequeña.",
  "If this looks like a bug, open an issue with the stack trace above.":
    "Si parece un error del programa, abra un issue con la traza de pila de arriba.",
  "Re-run with --debug to see the stack trace, then open an issue if it persists.":
    "Vuelva a ejecutar con --debug para ver la traza de pila y abra un issue si persiste.",
  "Offing failed unexpectedly: {error}": "Offing falló de forma inesperada: {error}",
  "1 finding omitted: no source usage found (code_not_reachable).":
    "1 hallazgo omitido: no se encontró uso en el código (code_not_reachable).",
  "{count} findings omitted: no source usage found (code_not_reachable).":
    "{count} hallazgos omitidos: no se encontró uso en el código (code_not_reachable).",
  "Weather: {value}": "Tiempo: {value}",
  "Forecast: {from} to {to}": "Previsión: {from} a {to}",
  "Lifecycle findings: {findings}; upcoming deadlines: {upcoming}; no data: {noData}.":
    "Hallazgos de ciclo de vida: {findings}; fechas límite próximas: {upcoming}; sin datos: {noData}.",
  "This folder is empty. Offing looks for manifests, lockfiles, and CI workflows.":
    "Esta carpeta está vacía. Offing busca manifiestos, lockfiles y workflows de CI.",
  "Try the demo: {url}": "Pruebe la demostración: {url}",
  "Git history is not available; Offing scanned the files on disk.":
    "No hay historial de Git; Offing escaneó los archivos del disco.",
  "Next: offing init --agents (add agent guard instructions)":
    "Siguiente: offing init --agents (añade instrucciones de protección para agentes)",
  "Usage: offing [--as-of <YYYY-MM-DD>] [--json]": "Uso: offing [--as-of <YYYY-MM-DD>] [--json]",
  "--as-of must be a date (YYYY-MM-DD).": "--as-of debe ser una fecha (YYYY-MM-DD).",
  "There is nothing for Autopilot to fix.": "No hay nada que Autopilot pueda corregir.",
  "Autopilot can fix {count}; run offing autopilot . --dry-run --wave 0 to preview.":
    "Autopilot puede corregir {count}; ejecute offing autopilot . --dry-run --wave 0 para previsualizar.",
  "Policy rule {rule} failed for {path} ({id}).": "La regla de política {rule} falló en {path} ({id}).",
  "Predicted date {date} ({confidence} confidence).": "Fecha prevista {date} (confianza {confidence}).",
  "Exception expired on {date}: {reason}.": "La excepción caducó el {date}: {reason}.",
  today: "hoy",
  "1 day ago": "hace 1 día",
  "{count} days ago": "hace {count} días",
  stale: "desactualizados",
  "Data: {source} {version}, evidence reviewed through {date}":
    "Datos: {source} {version}, evidencia revisada hasta {date}",
  none: "ninguno",
  "{paths}, ... and {count} more": "{paths}, ... y {count} más",
  "No lifecycle risks found.": "No se encontraron riesgos de ciclo de vida.",
  "Ecosystems detected: {list}": "Ecosistemas detectados: {list}",
  "Files read: {list}": "Archivos leídos: {list}",
  "Data version: {version}": "Versión de los datos: {version}",
  "Unsupported files: {list}": "Archivos no compatibles: {list}",
  "Coverage is partial: only the first {count} entries were checked.":
    "La cobertura es parcial: solo se comprobaron las primeras {count} entradas.",
  "Next: run `offing scan --demo` to see what a finding looks like.":
    "Siguiente: ejecute `offing scan --demo` para ver cómo es un hallazgo.",
  "Next: after a scan reports findings, run `offing explain <finding-id>` for details.":
    "Siguiente: cuando un escaneo informe hallazgos, ejecute `offing explain <finding-id>` para ver los detalles.",
  "No lifecycle risks found. Offing checked this repository and it looks healthy.":
    "No se encontraron riesgos de ciclo de vida. Offing revisó este repositorio y está en buen estado.",
  "Next: run `offing init --personal` to check every repository before you push.":
    "Siguiente: ejecute `offing init --personal` para revisar cada repositorio antes de hacer push.",
  "Found 1 lifecycle risk. The most urgent:": "Se encontró 1 riesgo de ciclo de vida. El más urgente:",
  "Found {count} lifecycle risks. The most urgent:":
    "Se encontraron {count} riesgos de ciclo de vida. Los más urgentes:",
  "…and {count} more below.": "…y {count} más abajo.",
  "Impact: {level} ({usages} usages across {files} files)": "Impacto: {level} ({usages} usos en {files} archivos)",
  "found in {packages}": "presente en {packages}",
  "Affected packages: {count}": "Paquetes afectados: {count}",
  "Package {name} ({count})": "Paquete {name} ({count})",
  "Confidence: {value}": "Confianza: {value}",
  "Path: {value}": "Ruta de dependencias: {value}",
  "Replacement: {value}": "Reemplazo: {value}",
  "Deadline: {value}": "Fecha límite: {value}",
  "Advisories: {value}": "Avisos: {value}",
  "Usage: {value}": "Uso: {value}",
  "Source: {url}": "Fuente: {url}",
  "Repository: {path}": "Repositorio: {path}",
  "Image: {target}": "Imagen: {target}",
  Runtime: "Runtime",
  "Components checked: {count} ({unknown} without lifecycle data; use JSON for details)":
    "Componentes comprobados: {count} ({unknown} sin datos de ciclo de vida; use JSON para ver detalles)",
  "Use --show-all to list them.": "Use --show-all para listarlos.",
  "Findings: {count}": "Hallazgos: {count}",
  "Unclassified: 1 pinned reference (use JSON output for details)":
    "Sin clasificar: 1 referencia fijada (use la salida JSON para ver detalles)",
  "Unclassified: {count} pinned references (use JSON output for details)":
    "Sin clasificar: {count} referencias fijadas (use la salida JSON para ver detalles)",
  "{count} expiring": "{count} por caducar",
  "{count} expiring within {days} days": "{count} que caducan en {days} días",
  "Baseline: 1 finding suppressed, {expiring}, {expired} expired.":
    "Línea base: 1 hallazgo suprimido, {expiring}, {expired} caducados.",
  "Baseline: {count} findings suppressed, {expiring}, {expired} expired.":
    "Línea base: {count} hallazgos suprimidos, {expiring}, {expired} caducados.",
  "Offing scan": "Escaneo de Offing",
  "Only: {list}": "Solo: {list}",
  "Excluded: {list}": "Excluidos: {list}",
  "No lifecycle findings for the observed image components.":
    "No hay hallazgos de ciclo de vida en los componentes observados de la imagen.",
  "Note: {text}": "Nota: {text}",
  "Offing check": "Comprobación de Offing",
  "Status: {value}": "Estado: {value}",
  'Warning: The lifecycle data is {days} days old (stale after 30), so this answer may miss recent changes. Run "offing data update".':
    'Advertencia: los datos de ciclo de vida tienen {days} días (desactualizados tras 30), así que esta respuesta puede omitir cambios recientes. Ejecute "offing data update".',
  "Event: {value}": "Evento: {value}",
  "Affected versions: {value}": "Versiones afectadas: {value}",
  "ID: {value}": "ID: {value}",
  "Rule: {value}": "Regla: {value}",
  "Location: {value}": "Ubicación: {value}",
  "Affected usages:": "Usos afectados:",
  "Sources:": "Fuentes:",
};
