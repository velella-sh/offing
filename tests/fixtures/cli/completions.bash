# bash completion for offing. Load it with: source <(offing completions bash)
_offing() {
  local cur prev command opts
  cur="${COMP_WORDS[COMP_CWORD]}"
  prev="${COMP_WORDS[COMP_CWORD-1]}"
  command="${COMP_WORDS[1]}"
  if [ "$COMP_CWORD" -eq 1 ]; then
    COMPREPLY=($(compgen -W "scan baseline forecast forecast plan drift upgrade-check inventory badge diff drift receipt rollup renovate-preset dependabot-config fix check-snippet guard usage mcp data watch init setup new-detector new-fixtures rules explain context doctor report-issue capabilities completions attest autopilot campaign-board campaign codemod config drivers fleet hook lineage lsp migrate org-dashboard policy prompt proof release-gate rollback-readiness upgrade verify --help --version" -- "$cur"))
    return
  fi
  case "$prev" in
    --format) COMPREPLY=($(compgen -W "text json sarif rdjson compact html mermaid" -- "$cur")); return ;;
    --fail-on) COMPREPLY=($(compgen -W "info low medium high critical none" -- "$cur")); return ;;
    --min-confidence) COMPREPLY=($(compgen -W "low medium high" -- "$cur")); return ;;
    --on-expired) COMPREPLY=($(compgen -W "resurface fail" -- "$cur")); return ;;
    --file|--output|--baseline|--all|--before|--svg) COMPREPLY=($(compgen -f -- "$cur")); return ;;
  esac
  case "$command" in
    completions) opts="bash zsh fish" ;;
    data) opts="status update --json --data-version" ;;
    watch) opts="add remove run list --weekly --board --json" ;;
    attest) opts="check" ;;
    codemod) opts="test" ;;
    config) opts="validate --json" ;;
    drivers) opts="list test" ;;
    policy) opts="validate explain pull" ;;
    proof) opts="verify" ;;
    scan) opts="--ci --instructions --actions-lock --base --head --ci-mode --ci-provider --ci-full --ci-incremental --ci-fetch-depth --code-quality-report --demo --sbom --image --image-pull --json --format --baseline --baseline-warn-days --on-expired --today --write-status --interactive --fail-on --lookahead --fail-on-eol --fail-within --policy --policy-online --all --show-all --by-owner --data-version --only --exclude --kube-version --package --action-tree --why-red" ;;
    baseline) opts="--output --data-version" ;;
    forecast) opts="--months --as-of --today --svg --animate --timeline --json --format --data-version --ics --force --target --effort --no-predicted --min-confidence --fleet --by --card --theme --digest --previous --owners --gitlab --gitlab-url" ;;
    forecast) opts="--months --as-of --today --timeline --json --format --data-version" ;;
    plan) opts="--json --wave --data-version" ;;
    drift) opts="--json --check --runtime --align --inventory --redact" ;;
    upgrade-check) opts="--to --json --graph --format --theme" ;;
    inventory) opts="--format --json --fail-on --redact" ;;
    badge) opts="--snippet --repo --branch --shields" ;;
    diff) opts="--json --data-version --replay --upgrades --merge-result --last --budget-ms --concurrency --protect --remote --compare --patch --stdin --base" ;;
    drift) opts="--json --check --runtime --align --inventory --redact" ;;
    receipt) opts="--before --format --fail-on-introduced --json" ;;
    rollup) opts="--owners --json --html --format" ;;
    renovate-preset) opts="--data-version" ;;
    dependabot-config) opts="--data-version" ;;
    fix) opts="--dry-run --verify --show --no-animation --data-version --actions --pr --lockfile --runtime --kube-version --check-inputs" ;;
    check-snippet) opts="--path --project-file --markdown --json" ;;
    guard) opts="--fail-on --allow --force --verbose --data-version --protocol" ;;
    usage) opts="--file --json --session --format" ;;
    mcp) opts="" ;;
    data) opts="--json --data-version" ;;
    watch) opts="--weekly --board --json" ;;
    init) opts="--ci --job --merge-queue --session --agents --hooks --personal --hooks-for --list --remove --file --fail-on --yes --dry-run --agent-memory --clear-agent-memory" ;;
    setup) opts="--yes --dry-run --proposal --output --public-snapshot --replay-evidence" ;;
    new-detector) opts="--ecosystem" ;;
    new-fixtures) opts="--ecosystem" ;;
    rules) opts="" ;;
    explain) opts="--json --data-version" ;;
    context) opts="--json --data-version" ;;
    doctor) opts="--system --tests --json --data-version --ci --ci-branch --ci-rules" ;;
    report-issue) opts="--output --data-version" ;;
    capabilities) opts="--json" ;;
    completions) opts="" ;;
    attest) opts="--subject --sbom --data-version --today" ;;
    autopilot) opts="--dry-run --prepare --replay --run-replay --resume --allow-red-baseline --test-only --container --undo --wave --finding --to --agent" ;;
    campaign-board) opts="--out" ;;
    campaign) opts="--fleet --json --inputs --hosts --operations --one-batch --failed" ;;
    codemod) opts="" ;;
    config) opts="--json" ;;
    drivers) opts="" ;;
    fleet) opts="--include --exclude --topic --repos --jobs --policy --gitlab --gitlab-url --include-forks --include-archived --json --image-lineage --html --format --no-cache --fail-on --progress --forecast-input --campaign-input --what-if-target --as-of --actions --pr --adoption-plan --rollout-template --rollout-pilot --rollout-wave --rollout-max-failures --rollout-checkouts --rollout-apply --rollout-rollback --rollout-journal" ;;
    hook) opts="--fail-on" ;;
    lineage) opts="--json --format --resolve-digests" ;;
    lsp) opts="" ;;
    migrate) opts="--agent --driver --from-refusals --replay --timeout-ms" ;;
    org-dashboard) opts="--out --previous" ;;
    policy) opts="--policy --today" ;;
    prompt) opts="--format --symbol" ;;
    proof) opts="--repo" ;;
    release-gate) opts="--sbom --attestation --subject --repo --signer-workflow --trusted-root --within-days --support-until --today --no-data --json --format" ;;
    rollback-readiness) opts="--candidate --within-days --support-until --today --no-data --json --format" ;;
    upgrade) opts="--dry-run --pr" ;;
    verify) opts="--data-version --repo" ;;
    *) opts="" ;;
  esac
  COMPREPLY=($(compgen -W "$opts" -- "$cur"))
  [ ${#COMPREPLY[@]} -eq 0 ] && COMPREPLY=($(compgen -f -- "$cur"))
}
complete -o default -F _offing offing
