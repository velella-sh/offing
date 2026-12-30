#compdef offing
# zsh completion for offing. Save it as _offing in a directory on $fpath, or: source <(offing completions zsh)
_offing() {
  local -a commands
  commands=('scan' 'baseline' 'forecast' 'forecast' 'plan' 'drift' 'upgrade-check' 'inventory' 'badge' 'diff' 'drift' 'receipt' 'rollup' 'renovate-preset' 'dependabot-config' 'fix' 'check-snippet' 'guard' 'usage' 'mcp' 'data' 'watch' 'init' 'setup' 'new-detector' 'new-fixtures' 'rules' 'explain' 'context' 'doctor' 'report-issue' 'capabilities' 'completions' 'attest' 'autopilot' 'campaign-board' 'campaign' 'codemod' 'config' 'drivers' 'fleet' 'hook' 'lineage' 'lsp' 'migrate' 'org-dashboard' 'policy' 'prompt' 'proof' 'release-gate' 'rollback-readiness' 'upgrade' 'verify')
  if (( CURRENT == 2 )); then
    compadd -a commands -- --help --version
    return
  fi
  case "$words[CURRENT-1]" in
    --format) compadd text json sarif rdjson compact html mermaid; return ;;
    --fail-on) compadd info low medium high critical none; return ;;
    --min-confidence) compadd low medium high; return ;;
    --on-expired) compadd resurface fail; return ;;
    --file|--output|--baseline|--all|--before|--svg) _files; return ;;
  esac
  case "$words[2]" in
    completions) compadd bash zsh fish ;;
    data) compadd status update --json --data-version ;;
    watch) compadd add remove run list --weekly --board --json ;;
    attest) compadd check ;;
    codemod) compadd test ;;
    config) compadd validate --json ;;
    drivers) compadd list test ;;
    policy) compadd validate explain pull ;;
    proof) compadd verify ;;
        scan) _arguments '--ci' '--instructions' '--actions-lock' '--base' '--head' '--ci-mode' '--ci-provider' '--ci-full' '--ci-incremental' '--ci-fetch-depth' '--code-quality-report' '--demo' '--sbom' '--image' '--image-pull' '--json' '--format' '--baseline' '--baseline-warn-days' '--on-expired' '--today' '--write-status' '--interactive' '--fail-on' '--lookahead' '--fail-on-eol' '--fail-within' '--policy' '--policy-online' '--all' '--show-all' '--by-owner' '--data-version' '--only' '--exclude' '--kube-version' '--package' '--action-tree' '--why-red' '*:path:_files' ;;
        baseline) _arguments '--output' '--data-version' '*:path:_files' ;;
        forecast) _arguments '--months' '--as-of' '--today' '--svg' '--animate' '--timeline' '--json' '--format' '--data-version' '--ics' '--force' '--target' '--effort' '--no-predicted' '--min-confidence' '--fleet' '--by' '--card' '--theme' '--digest' '--previous' '--owners' '--gitlab' '--gitlab-url' '*:path:_files' ;;
        forecast) _arguments '--months' '--as-of' '--today' '--timeline' '--json' '--format' '--data-version' '*:path:_files' ;;
        plan) _arguments '--json' '--wave' '--data-version' '*:path:_files' ;;
        drift) _arguments '--json' '--check' '--runtime' '--align' '--inventory' '--redact' '*:path:_files' ;;
        upgrade-check) _arguments '--to' '--json' '--graph' '--format' '--theme' '*:path:_files' ;;
        inventory) _arguments '--format' '--json' '--fail-on' '--redact' '*:path:_files' ;;
        badge) _arguments '--snippet' '--repo' '--branch' '--shields' '*:path:_files' ;;
        diff) _arguments '--json' '--data-version' '--replay' '--upgrades' '--merge-result' '--last' '--budget-ms' '--concurrency' '--protect' '--remote' '--compare' '--patch' '--stdin' '--base' '*:path:_files' ;;
        drift) _arguments '--json' '--check' '--runtime' '--align' '--inventory' '--redact' '*:path:_files' ;;
        receipt) _arguments '--before' '--format' '--fail-on-introduced' '--json' '*:path:_files' ;;
        rollup) _arguments '--owners' '--json' '--html' '--format' '*:path:_files' ;;
        renovate-preset) _arguments '--data-version' '*:path:_files' ;;
        dependabot-config) _arguments '--data-version' '*:path:_files' ;;
        fix) _arguments '--dry-run' '--verify' '--show' '--no-animation' '--data-version' '--actions' '--pr' '--lockfile' '--runtime' '--kube-version' '--check-inputs' '*:path:_files' ;;
        check-snippet) _arguments '--path' '--project-file' '--markdown' '--json' '*:path:_files' ;;
        guard) _arguments '--fail-on' '--allow' '--force' '--verbose' '--data-version' '--protocol' '*:path:_files' ;;
        usage) _arguments '--file' '--json' '--session' '--format' '*:path:_files' ;;
        mcp) _arguments  '*:path:_files' ;;
        init) _arguments '--ci' '--job' '--merge-queue' '--session' '--agents' '--hooks' '--personal' '--hooks-for' '--list' '--remove' '--file' '--fail-on' '--yes' '--dry-run' '--agent-memory' '--clear-agent-memory' '*:path:_files' ;;
        setup) _arguments '--yes' '--dry-run' '--proposal' '--output' '--public-snapshot' '--replay-evidence' '*:path:_files' ;;
        new-detector) _arguments '--ecosystem' '*:path:_files' ;;
        new-fixtures) _arguments '--ecosystem' '*:path:_files' ;;
        rules) _arguments  '*:path:_files' ;;
        explain) _arguments '--json' '--data-version' '*:path:_files' ;;
        context) _arguments '--json' '--data-version' '*:path:_files' ;;
        doctor) _arguments '--system' '--tests' '--json' '--data-version' '--ci' '--ci-branch' '--ci-rules' '*:path:_files' ;;
        report-issue) _arguments '--output' '--data-version' '*:path:_files' ;;
        capabilities) _arguments '--json' '*:path:_files' ;;
        autopilot) _arguments '--dry-run' '--prepare' '--replay' '--run-replay' '--resume' '--allow-red-baseline' '--test-only' '--container' '--undo' '--wave' '--finding' '--to' '--agent' '*:path:_files' ;;
        campaign-board) _arguments '--out' '*:path:_files' ;;
        campaign) _arguments '--fleet' '--json' '--inputs' '--hosts' '--operations' '--one-batch' '--failed' '*:path:_files' ;;
        fleet) _arguments '--include' '--exclude' '--topic' '--repos' '--jobs' '--policy' '--gitlab' '--gitlab-url' '--include-forks' '--include-archived' '--json' '--image-lineage' '--html' '--format' '--no-cache' '--fail-on' '--progress' '--forecast-input' '--campaign-input' '--what-if-target' '--as-of' '--actions' '--pr' '--adoption-plan' '--rollout-template' '--rollout-pilot' '--rollout-wave' '--rollout-max-failures' '--rollout-checkouts' '--rollout-apply' '--rollout-rollback' '--rollout-journal' '*:path:_files' ;;
        hook) _arguments '--fail-on' '*:path:_files' ;;
        lineage) _arguments '--json' '--format' '--resolve-digests' '*:path:_files' ;;
        lsp) _arguments  '*:path:_files' ;;
        migrate) _arguments '--agent' '--driver' '--from-refusals' '--replay' '--timeout-ms' '*:path:_files' ;;
        org-dashboard) _arguments '--out' '--previous' '*:path:_files' ;;
        prompt) _arguments '--format' '--symbol' '*:path:_files' ;;
        release-gate) _arguments '--sbom' '--attestation' '--subject' '--repo' '--signer-workflow' '--trusted-root' '--within-days' '--support-until' '--today' '--no-data' '--json' '--format' '*:path:_files' ;;
        rollback-readiness) _arguments '--candidate' '--within-days' '--support-until' '--today' '--no-data' '--json' '--format' '*:path:_files' ;;
        upgrade) _arguments '--dry-run' '--pr' '*:path:_files' ;;
        verify) _arguments '--data-version' '--repo' '*:path:_files' ;;
  esac
}
compdef _offing offing
