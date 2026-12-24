// Portuguese messages. The key is the English sentence; tests/i18n.test.ts keeps the keys complete.
export const pt: Readonly<Record<string, string>> = {
  "Unknown language for --lang: {value} (expected {list}).":
    "Idioma desconhecido para --lang: {value} (esperado {list}).",
  "Unknown command: {name}": "Comando desconhecido: {name}",
  "print README markup for the published badge": "imprime a marcação README do selo publicado",
  "print shields.io endpoint JSON for the current scan": "imprime o JSON de endpoint do shields.io da varredura atual",
  "export recorded campaign progress": "exporta o progresso registrado da campanha",
  "preview a pinned migration": "pré-visualiza uma migração fixada",
  "read recorded campaign state": "lê o estado registrado da campanha",
  "replay approved checkouts": "reexecuta os checkouts aprovados",
  "check a snippet from stdin, with optional project evidence":
    "verifica um trecho vindo do stdin, com evidência opcional do projeto",
  "Missing package URL, for example pkg:npm/request@2.88.2.":
    "Falta a package URL, por exemplo pkg:npm/request@2.88.2.",
  "Unknown severity for --fail-on: {value} (expected none, {list}).":
    "Severidade desconhecida para --fail-on: {value} (esperado none, {list}).",
  "print a shell completion script": "imprime um script de autocompletar para o shell",
  "live countdown to each dated deadline": "contagem regressiva ao vivo para cada prazo com data",
  "print a dependabot.yml that groups updates for deprecated packages; does not write files":
    "imprime um dependabot.yml que agrupa atualizações de pacotes obsoletos; não grava arquivos",
  "findings a change introduced or fixed; exit 1 only when it introduced some":
    "achados que uma mudança introduziu ou corrigiu; sai com 1 somente se introduziu algum",
  "report every runtime version a repository states and whether they agree":
    "relata cada versão de runtime declarada no repositório e se elas concordam",
  "report runtime versions that disagree, per runtime; never writes a file":
    "relata versões de runtime divergentes, por runtime; nunca grava arquivos",
  "report runtime versions that disagree; --align prints a patch and writes nothing":
    "relata versões de runtime divergentes; --align imprime um patch e não grava nada",
  "code version, running version and gap per service; repeat --inventory for each export":
    "versão do código, versão em execução e diferença por serviço; repita --inventory para cada exportação",
  "CLE 1.0 snapshots, one JSON document per line and component; skipped rules reported on stderr":
    "snapshots CLE 1.0, um documento JSON por linha e componente; regras ignoradas vão para stderr",
  "developer-portal catalog: severity counts, next end-of-life date, and report link per scanned path":
    "catálogo para portal de desenvolvedores: contagem por severidade, próxima data de fim de vida e link do relatório por caminho varrido",
  "print patches for deterministic fixes; nothing is written":
    "imprime patches de correções determinísticas; nada é gravado",
  "apply the fixes on a local offing/fix branch and commit; never pushes":
    "aplica as correções em um branch local offing/fix e faz commit; nunca faz push",
  "play the fixes as a before-and-after view; nothing is written without --branch":
    "apresenta as correções como antes e depois; sem --branch nada é gravado",
  "also override transitive end-of-life npm packages; runs npm, pnpm or yarn and uses the network":
    "também substitui pacotes npm transitivos sem suporte; executa npm, pnpm ou yarn e usa a rede",
  "fix only the Kubernetes APIs removed by that cluster version":
    "corrige apenas as APIs do Kubernetes removidas nessa versão do cluster",
  "only GitHub Actions workflows: actions, workflow commands, job images":
    "somente workflows do GitHub Actions: actions, comandos de workflow, imagens de jobs",
  "push the workflow fixes and open or update one pull request":
    "faz push das correções de workflows e abre ou atualiza um pull request",
  "move every version pin to one LTS or supported line":
    "move todas as versões fixadas para uma única linha LTS ou com suporte",
  "scan pinned repository inputs": "varre entradas fixadas do repositório",
  "one workflow rescue pull request per repository": "um pull request de resgate de workflows por repositório",
  "read public github/owner/repository@SHA pins across owners":
    "lê referências públicas github/owner/repository@SHA de vários proprietários",
  "save private forecast evidence": "salva evidência privada da previsão",
  "save private planning evidence": "salva evidência privada de planejamento",
  "what reaches end of life next, by horizon": "o que chega ao fim de vida em seguida, por horizonte",
  "export the forecast as a calendar": "exporta a previsão como calendário",
  "one-screen summary: the mark beside ecosystems, findings, deadlines, and data age":
    "resumo em uma tela: a marca ao lado de ecossistemas, achados, prazos e idade dos dados",
  "read one Agent Guard v1 JSON request from stdin": "lê do stdin uma requisição JSON do Agent Guard v1",
  "check the file an agent just wrote and answer in its hook protocol":
    "verifica o arquivo que um agente acabou de gravar e responde no protocolo de hook dele",
  "supply cached lifecycle evidence at session start":
    "fornece evidência de ciclo de vida em cache no início da sessão",
  "ask what to set up; apply the defaults for CI, the pre-push hook, and agents":
    "pergunta o que configurar; aplica os padrões para CI, o hook pre-push e os agentes",
  "detect agent host and write matching config": "detecta o host do agente e grava a configuração correspondente",
  "git pre-push hook; combine with --agents": "hook pre-push do git; combine com --agents",
  "global config and pre-push hook for every repository":
    "configuração global e hook pre-push para todos os repositórios",
  "lifecycle of what a cloud or cluster export names; reads files only":
    "ciclo de vida do que uma exportação de nuvem ou cluster nomeia; apenas lê arquivos",
  "trace container base images": "rastreia imagens base de contêineres",
  "support status, end-of-life date, and evidence for a product":
    "situação de suporte, data de fim de vida e evidência de um produto",
  "create match/clean fixtures for a rule Ebb defines": "cria fixtures match/clean para uma regra definida pelo Ebb",
  "export an organization dashboard": "exporta um painel da organização",
  "migration waves from a scan; --wave prints one zero-based wave":
    "ondas de migração a partir de uma varredura; --wave imprime uma onda (a partir de zero)",
  "shell prompt segment such as ⏳2, read from the scan cache only":
    "segmento de prompt do shell como ⏳2, lido apenas do cache de varredura",
  "what a change resolved, left, or introduced; never runs a command":
    "o que uma mudança resolveu, deixou ou introduziu; nunca executa comandos",
  "print Renovate packageRules for replacements and runtime pins; does not edit config":
    "imprime packageRules do Renovate para substituições e versões de runtime; não edita a configuração",
  "merge saved scan reports by product and owner; reads files only":
    "combina relatórios de varredura salvos por produto e proprietário; apenas lê arquivos",
  "check lifecycle rules for problems before CI does; exits 1 on any problem":
    "verifica problemas nas regras de ciclo de vida antes do CI; sai com 1 em qualquer problema",
  "run a rule against tests/fixtures/<id>/match and clean; exits 1 on a failed fixture":
    "executa uma regra contra tests/fixtures/<id>/match e clean; sai com 1 se um fixture falhar",
  '--data-version needs a version, for example 2026.10.01, or "bundled".':
    '--data-version precisa de uma versão, por exemplo 2026.10.01, ou "bundled".',
  "--kube-version needs a Kubernetes version such as 1.29.":
    "--kube-version precisa de uma versão do Kubernetes como 1.29.",
  "Unknown selector: {list}. Use an ecosystem or a rule-id prefix (for example npm.package.request).":
    "Seletor desconhecido: {list}. Use um ecossistema ou um prefixo de ID de regra (por exemplo npm.package.request).",
  "--all needs a directory of repositories and is only available for the scan command.":
    "--all precisa de um diretório de repositórios e só está disponível no comando scan.",
  "--all is not available with --demo.": "--all não está disponível com --demo.",
  "--demo does not take a path argument.": "--demo não aceita um argumento de caminho.",
  "--baseline and --write-status are not available with --demo.":
    "--baseline e --write-status não estão disponíveis com --demo.",
  "--as-of (or --today) must be a date (YYYY-MM-DD).": "--as-of (ou --today) deve ser uma data (YYYY-MM-DD).",
  "Missing finding ID.": "Falta o ID do achado.",
  "--image-pull requires --image image:<ref>.": "--image-pull exige --image image:<ref>.",
  "Failing because a baseline suppression has expired (--on-expired fail).":
    "Falhando porque uma supressão da linha de base expirou (--on-expired fail).",
  "--min-support-days must be a whole number of days (0 to 3650).":
    "--min-support-days deve ser um número inteiro de dias (0 a 3650).",
  "--today must be a date (YYYY-MM-DD), --baseline-warn-days a whole number from 0 to 365, and --on-expired one of {list}.":
    "--today deve ser uma data (YYYY-MM-DD), --baseline-warn-days um número inteiro de 0 a 365 e --on-expired um de {list}.",
  "Finding not found: {id}": "Achado não encontrado: {id}",
  "print enriched CycloneDX or SPDX JSON; leaves the input unchanged":
    "imprime JSON CycloneDX ou SPDX enriquecido; não altera a entrada",
  "scan an in-memory demo project that always has findings":
    "varre um projeto de demonstração em memória que sempre tem achados",
  "scan as the world will look on a date; --today is an alias":
    "varre como o mundo estará em uma data; --today é um alias",
  "warn on lines whose support ends within n days": "avisa sobre linhas cujo suporte termina em n dias",
  "report only the Kubernetes APIs removed by that cluster version":
    "relata apenas as APIs do Kubernetes removidas nessa versão do cluster",
  "also list findings with no source usage": "lista também os achados sem uso no código",
  "browse findings and open them in $EDITOR; plain text when not a terminal":
    "navega pelos achados e os abre no $EDITOR; texto simples fora de um terminal",
  "exit 1 when a finding is at or above the severity": "sai com 1 quando há um achado na severidade indicada ou acima",
  "ignore paths or glob patterns during scan": "ignora caminhos ou padrões glob durante a varredura",
  "keep only matching findings; repeatable": "mantém apenas os achados correspondentes; repetível",
  "drop matching findings; repeatable": "descarta os achados correspondentes; repetível",
  "bypass the scan cache and re-scan all files fresh": "ignora o cache e varre todos os arquivos novamente",
  "several projects, per-project and combined counts": "vários projetos, com contagens por projeto e totais",
  "monorepo: report one workspace package": "monorepo: relata um pacote do workspace",
  "group findings by CODEOWNERS owner; files with no owner are listed as unowned":
    "agrupa achados por proprietário do CODEOWNERS; arquivos sem proprietário aparecem como unowned",
  "scan a CycloneDX, SPDX or Syft JSON SBOM": "varre um SBOM JSON CycloneDX, SPDX ou Syft",
  "fail when a supported deadline is within the lookahead":
    "falha quando um prazo de suporte está dentro do período de antecipação",
  "block ended or upcoming deadlines": "bloqueia prazos vencidos ou próximos",
  "apply an inherited fleet policy": "aplica uma política de frota herdada",
  "scan a Linux container image": "varre uma imagem de contêiner Linux",
  "print a static SVG summary of findings, next end of life, and data age":
    "imprime um resumo SVG estático de achados, próximo fim de vida e idade dos dados",
  "month-by-month aging: files turn red as deadlines pass":
    "envelhecimento mês a mês: arquivos ficam vermelhos conforme os prazos passam",
  "dependencies whose declared support excludes the target runtime":
    "dependências cujo suporte declarado exclui o runtime de destino",
  "move a runtime, image or direct npm package to a version; --pr opens a pull request":
    "move um runtime, imagem ou pacote npm direto para uma versão; --pr abre um pull request",
  "check the installed release's files against its manifest and say what it cannot check offline":
    "confere os arquivos da versão instalada com o manifesto e informa o que não pode verificar offline",
  "check a pull request receipt, the same as offing proof verify":
    "verifica um recibo de pull request, igual a offing proof verify",
  "register a project for the digest": "registra um projeto para o resumo periódico",
  "re-scan registered projects, print only what changed":
    "varre novamente os projetos registrados e imprime apenas o que mudou",
  "ranked risk board across watched projects, with trend arrows":
    "quadro de riscos ordenado dos projetos monitorados, com setas de tendência",
  "year-in-review cards: fixed, introduced, net, oldest ended, top owners, next deadline":
    "cartões de retrospectiva anual: corrigidos, introduzidos, saldo, vencido mais antigo, principais proprietários, próximo prazo",
  "Examples:": "Exemplos:",
  "on unexpected failures, print the stack trace": "em falhas inesperadas, imprime o stack trace",
  "language of messages; the default follows LANG": "idioma das mensagens; por padrão segue LANG",
  "Offing — local-first deprecation intelligence": "Offing — inteligência de obsolescência que prioriza o local",
  "Usage:": "Uso:",
  "{low} to {high} hours, likely {likely}": "de {low} a {high} horas, provavelmente {likely}",
  "Effort: {range}": "Esforço: {range}",
  "because: {reasons}": "porque: {reasons}",
  "Next: {step}": "Próximo: {step}",
  "Path does not exist: {path}": "O caminho não existe: {path}",
  "Pass an existing directory, or run the command from inside the repository.":
    "Informe um diretório existente ou execute o comando de dentro do repositório.",
  "Not a directory: {path}": "Não é um diretório: {path}",
  "Pass a repository directory, not a file.": "Informe um diretório de repositório, não um arquivo.",
  "Cannot read path: {path}": "Não é possível ler o caminho: {path}",
  "Check permissions on that path, then retry.": "Verifique as permissões desse caminho e tente novamente.",
  "Next: raise the limit with NODE_OPTIONS=--max-old-space-size=<megabytes>, or scan a smaller path.":
    "Próximo: aumente o limite com NODE_OPTIONS=--max-old-space-size=<megabytes> ou varra um caminho menor.",
  "If this looks like a bug, open an issue with the stack trace above.":
    "Se isso parecer um bug, abra uma issue com o stack trace acima.",
  "Re-run with --debug to see the stack trace, then open an issue if it persists.":
    "Execute novamente com --debug para ver o stack trace e abra uma issue se o problema persistir.",
  "Offing failed unexpectedly: {error}": "O Offing falhou inesperadamente: {error}",
  "1 finding omitted: no source usage found (code_not_reachable).":
    "1 achado omitido: nenhum uso no código encontrado (code_not_reachable).",
  "{count} findings omitted: no source usage found (code_not_reachable).":
    "{count} achados omitidos: nenhum uso no código encontrado (code_not_reachable).",
  "Weather: {value}": "Tempo: {value}",
  "Forecast: {from} to {to}": "Previsão: {from} a {to}",
  "Lifecycle findings: {findings}; upcoming deadlines: {upcoming}; no data: {noData}.":
    "Achados de ciclo de vida: {findings}; prazos próximos: {upcoming}; sem dados: {noData}.",
  "This folder is empty. Offing looks for manifests, lockfiles, and CI workflows.":
    "Esta pasta está vazia. O Offing procura manifestos, lockfiles e workflows de CI.",
  "Try the demo: {url}": "Experimente a demonstração: {url}",
  "Git history is not available; Offing scanned the files on disk.":
    "O histórico do Git não está disponível; o Offing varreu os arquivos em disco.",
  "Next: offing init --agents (add agent guard instructions)":
    "Próximo: offing init --agents (adiciona instruções de proteção para agentes)",
  "Usage: offing [--as-of <YYYY-MM-DD>] [--json]": "Uso: offing [--as-of <YYYY-MM-DD>] [--json]",
  "--as-of must be a date (YYYY-MM-DD).": "--as-of deve ser uma data (YYYY-MM-DD).",
  "There is nothing for Autopilot to fix.": "Não há nada para o Autopilot corrigir.",
  "Autopilot can fix {count}; run offing autopilot . --dry-run --wave 0 to preview.":
    "O Autopilot pode corrigir {count}; execute offing autopilot . --dry-run --wave 0 para pré-visualizar.",
  "Policy rule {rule} failed for {path} ({id}).": "A regra de política {rule} falhou em {path} ({id}).",
  "Predicted date {date} ({confidence} confidence).": "Data prevista {date} (confiança {confidence}).",
  "Exception expired on {date}: {reason}.": "A exceção expirou em {date}: {reason}.",
  today: "hoje",
  "1 day ago": "há 1 dia",
  "{count} days ago": "há {count} dias",
  stale: "desatualizados",
  "Data: {source} {version}, evidence reviewed through {date}":
    "Dados: {source} {version}, evidência revisada até {date}",
  none: "nenhum",
  "{paths}, ... and {count} more": "{paths}, ... e mais {count}",
  "No lifecycle risks found.": "Nenhum risco de ciclo de vida encontrado.",
  "Ecosystems detected: {list}": "Ecossistemas detectados: {list}",
  "Files read: {list}": "Arquivos lidos: {list}",
  "Data version: {version}": "Versão dos dados: {version}",
  "Unsupported files: {list}": "Arquivos sem suporte: {list}",
  "Coverage is partial: only the first {count} entries were checked.":
    "A cobertura é parcial: apenas as primeiras {count} entradas foram verificadas.",
  "Next: run `offing scan --demo` to see what a finding looks like.":
    "Próximo: execute `offing scan --demo` para ver como é um achado.",
  "Next: after a scan reports findings, run `offing explain <finding-id>` for details.":
    "Próximo: quando uma varredura relatar achados, execute `offing explain <finding-id>` para ver os detalhes.",
  "No lifecycle risks found. Offing checked this repository and it looks healthy.":
    "Nenhum risco de ciclo de vida encontrado. O Offing verificou este repositório e ele parece saudável.",
  "Next: run `offing init --personal` to check every repository before you push.":
    "Próximo: execute `offing init --personal` para verificar cada repositório antes do push.",
  "Found 1 lifecycle risk. The most urgent:": "Encontrado 1 risco de ciclo de vida. O mais urgente:",
  "Found {count} lifecycle risks. The most urgent:": "Encontrados {count} riscos de ciclo de vida. Os mais urgentes:",
  "…and {count} more below.": "…e mais {count} abaixo.",
  "Impact: {level} ({usages} usages across {files} files)": "Impacto: {level} ({usages} usos em {files} arquivos)",
  "found in {packages}": "encontrado em {packages}",
  "Affected packages: {count}": "Pacotes afetados: {count}",
  "Package {name} ({count})": "Pacote {name} ({count})",
  "Confidence: {value}": "Confiança: {value}",
  "Path: {value}": "Caminho de dependências: {value}",
  "Replacement: {value}": "Substituto: {value}",
  "Deadline: {value}": "Prazo: {value}",
  "Advisories: {value}": "Alertas: {value}",
  "Usage: {value}": "Uso: {value}",
  "Source: {url}": "Fonte: {url}",
  "Repository: {path}": "Repositório: {path}",
  "Image: {target}": "Imagem: {target}",
  Runtime: "Runtime",
  "Components checked: {count} ({unknown} without lifecycle data; use JSON for details)":
    "Componentes verificados: {count} ({unknown} sem dados de ciclo de vida; use JSON para detalhes)",
  "Use --show-all to list them.": "Use --show-all para listá-los.",
  "Findings: {count}": "Achados: {count}",
  "Unclassified: 1 pinned reference (use JSON output for details)":
    "Não classificadas: 1 referência fixada (use a saída JSON para detalhes)",
  "Unclassified: {count} pinned references (use JSON output for details)":
    "Não classificadas: {count} referências fixadas (use a saída JSON para detalhes)",
  "{count} expiring": "{count} prestes a expirar",
  "{count} expiring within {days} days": "{count} expirando em {days} dias",
  "Baseline: 1 finding suppressed, {expiring}, {expired} expired.":
    "Linha de base: 1 achado suprimido, {expiring}, {expired} expirados.",
  "Baseline: {count} findings suppressed, {expiring}, {expired} expired.":
    "Linha de base: {count} achados suprimidos, {expiring}, {expired} expirados.",
  "Offing scan": "Varredura do Offing",
  "Only: {list}": "Somente: {list}",
  "Excluded: {list}": "Excluídos: {list}",
  "No lifecycle findings for the observed image components.":
    "Nenhum achado de ciclo de vida nos componentes observados da imagem.",
  "Note: {text}": "Nota: {text}",
  "Offing check": "Verificação do Offing",
  "Status: {value}": "Situação: {value}",
  'Warning: The lifecycle data is {days} days old (stale after 30), so this answer may miss recent changes. Run "offing data update".':
    'Aviso: os dados de ciclo de vida têm {days} dias (desatualizados após 30), portanto esta resposta pode não incluir mudanças recentes. Execute "offing data update".',
  "Event: {value}": "Evento: {value}",
  "Affected versions: {value}": "Versões afetadas: {value}",
  "ID: {value}": "ID: {value}",
  "Rule: {value}": "Regra: {value}",
  "Location: {value}": "Local: {value}",
  "Affected usages:": "Usos afetados:",
  "Sources:": "Fontes:",
};
