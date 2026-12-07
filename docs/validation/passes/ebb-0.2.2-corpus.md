---
title: Ebb 0.2.2 corpus review
---

# Ebb 0.2.2 corpus review

Ebb 0.2.2 adds package deprecations, archived GitHub Actions, and scheduled support deadlines for supported releases. The new expectations quote the declaration or resolved version at the existing repository pin and cite the source attached to the Ebb rule. The pins with new findings keep their original selection labels.

The database and Go cohorts needed new zero-finding controls to retain their stable evidence minimum. For databases, the candidates came from cached repositories outside the corpus with a Compose database declaration and the `mysql:8.4` search in `docker-compose.yml`. For Go, the GitHub repository search used `go cli`, Go as the language, 30–3,000 KB, and updates since September 1, 2026. Candidates were pinned before being scanned, forks and archives were excluded, and each selected pin had no findings across all detectors.

| Ecosystem | Repository | Declaration |
| --- | --- | --- |
| Database | `oslabs-beta/Deno-Redlock` | `src/docker-compose.yml` declares a Redis image without a version |
| Database | `tbreuss/local-dev` | `docker-compose.yml` uses `mysql:8.4.7` |
| Database | `fvlgnn/docker-amp-slim` | `docker-compose.yml` uses `mysql:8.4` |
| Database | `hendisantika/tax-calculator` | `docker-compose.yml` uses `mysql:8.4.0` |
| Go | `trinodb/trino-go-client` | `go.mod` declares Go `1.27` |
