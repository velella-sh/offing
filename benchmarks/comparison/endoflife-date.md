# Offing measured against endoflife.date

<!-- Result record. The command in README.md rewrites this page; endoflife-date.json is the data. -->

This page applies the protocol in [the comparison method](../docs/COMPARISON_METHOD.md) to the endoflife.date product data. It compares product coverage and the lifecycle dates both sides publish, using the pinned corpus as the sample. Results are published as they are, including where Offing loses.

* Snapshot: 2026-11-06, 44 products with 835 release cycles.
* Offing: 922 registry rules across 445 product families.
* Ground truth: 1652 repositories, 12434 expected findings, 291 distinct rules.

## Product coverage

| Measure | Value |
| --- | ---: |
| endoflife.date products in the snapshot | 489 |
| Offing registry rules | 922 |
| Offing product families (distinct purls) | 445 |
| Families mapped to an endoflife.date product | 104 |
| endoflife.date products with at least one Offing rule | 43 |
| endoflife.date products with no Offing rule | 446 |

The coverage gap runs both ways: endoflife.date is broader across products, while Offing covers families endoflife.date does not model. The families below are not a win or a loss; they are outside the comparison because the other side publishes no release cycle for them.

| Reason | Families | Rules | Examples |
| --- | ---: | ---: | --- |
| `package-level` | 153 | 212 | pkg:cargo/ansi_term, pkg:cargo/atty, pkg:cargo/failure, pkg:cargo/tempdir, pkg:composer/doctrine/cache |
| `managed-runtime` | 75 | 86 | pkg:generic/azure-app-service/dotnet, pkg:generic/azure-app-service/dotnet-isolated, pkg:generic/azure-app-service/java, pkg:generic/azure-app-service/node, pkg:generic/azure-app-service/php |
| `github-actions` | 40 | 54 | pkg:generic/github-actions/add-path, pkg:generic/github-actions/save-state, pkg:generic/github-actions/set-env, pkg:generic/github-actions/set-output, pkg:github/actions/add-to-project |
| `api-retirement` | 44 | 52 | pkg:generic/helm-repository/incubator, pkg:generic/helm-repository/stable, pkg:generic/kubernetes/admissionregistration.k8s.io/MutatingWebhookConfiguration, pkg:generic/kubernetes/admissionregistration.k8s.io/ValidatingWebhookConfiguration, pkg:generic/kubernetes/apiextensions.k8s.io/CustomResourceDefinition |
| `no-product` | 12 | 47 | pkg:generic/dart, pkg:generic/google-cloud-sql-mysql, pkg:generic/google-cloud-sql-postgresql, pkg:generic/helm, pkg:generic/java |
| `different-support-model` | 4 | 23 | pkg:generic/azure-aks, pkg:generic/azure-kubernetes-service, pkg:generic/google-gke, pkg:generic/google-kubernetes-engine |
| `store-policy` | 2 | 6 | pkg:generic/android/targetSdk, pkg:maven/com.android.billingclient/billing |
| `ci-image-retirement` | 3 | 5 | pkg:generic/azure-pipelines/macos-image, pkg:generic/azure-pipelines/ubuntu-image, pkg:generic/azure-pipelines/windows-image |
| `toolchain-policy` | 4 | 5 | pkg:generic/cmake, pkg:generic/cmake-generator/visual-studio-12-2013, pkg:generic/cmake-module/cmake-find-frameworks, pkg:generic/cmake-module/find-gdal |
| `app-store-policy` | 2 | 3 | pkg:generic/ios, pkg:generic/xcode |
| `different-cycle-model` | 1 | 2 | pkg:generic/aws-aurora/mysql |
| `dockerfile-format` | 1 | 2 | pkg:generic/dockerfile |

### Coverage and agreement by product

| Product | Offing rules | Offing families | endoflife.date cycles | Measured | Agree | Disagree |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| alpine-linux | 7 | 2 | 32 | 7 | 7 | 0 |
| amazon-aurora-postgresql | 4 | 1 | 8 | 4 | 4 | 0 |
| amazon-eks | 11 | 1 | 20 | 9 | 9 | 0 |
| amazon-elasticache-redis | 3 | 1 | 4 | 3 | 3 | 0 |
| amazon-linux | 3 | 1 | 17 | 2 | 2 | 0 |
| amazon-rds-mysql | 2 | 1 | 18 | 2 | 2 | 0 |
| amazon-rds-postgresql | 8 | 1 | 10 | 6 | 6 | 0 |
| apache-couchdb | 1 | 1 | 4 | 0 | 0 | 0 |
| aws-lambda | 52 | 52 | 52 | 52 | 52 | 0 |
| azure-database-for-mysql | 1 | 1 | 3 | 1 | 1 | 0 |
| azure-database-for-postgresql | 1 | 1 | 8 | 1 | 1 | 0 |
| bun | 2 | 1 | 1 | 0 | 0 | 0 |
| caddy | 1 | 1 | 2 | 1 | 1 | 0 |
| centos | 1 | 1 | 4 | 1 | 1 | 0 |
| clickhouse | 1 | 1 | 22 | 0 | 0 | 0 |
| couchbase-server | 1 | 1 | 22 | 1 | 1 | 0 |
| debian | 9 | 2 | 18 | 4 | 4 | 0 |
| deno | 6 | 1 | 11 | 4 | 4 | 0 |
| dotnet | 16 | 1 | 13 | 13 | 13 | 0 |
| drupal | 1 | 1 | 21 | 1 | 1 | 0 |
| elixir | 2 | 1 | 17 | 2 | 2 | 0 |
| erlang | 2 | 1 | 13 | 2 | 0 | 2 |
| go | 9 | 2 | 18 | 7 | 7 | 0 |
| kubernetes | 9 | 1 | 22 | 8 | 8 | 0 |
| mariadb | 1 | 1 | 30 | 1 | 1 | 0 |
| mongodb | 16 | 1 | 33 | 16 | 16 | 0 |
| mysql | 3 | 2 | 23 | 3 | 2 | 1 |
| nodejs | 85 | 2 | 26 | 10 | 10 | 0 |
| php | 15 | 1 | 23 | 11 | 11 | 0 |
| phpmyadmin | 1 | 1 | 13 | 0 | 0 | 0 |
| postgresql | 8 | 2 | 32 | 7 | 7 | 0 |
| powershell | 7 | 1 | 10 | 7 | 7 | 0 |
| python | 78 | 2 | 18 | 9 | 9 | 0 |
| redis | 5 | 2 | 12 | 5 | 5 | 0 |
| rhel | 2 | 1 | 7 | 1 | 1 | 0 |
| ruby | 15 | 2 | 15 | 15 | 11 | 4 |
| rust | 2 | 1 | 71 | 1 | 1 | 0 |
| scala | 2 | 1 | 15 | 0 | 0 | 0 |
| sles | 1 | 1 | 25 | 1 | 1 | 0 |
| terraform | 18 | 1 | 18 | 16 | 15 | 1 |
| traefik | 1 | 1 | 21 | 1 | 0 | 1 |
| ubuntu | 11 | 2 | 45 | 3 | 3 | 0 |
| zookeeper | 1 | 1 | 6 | 1 | 1 | 0 |

## Date agreement

A cycle is measured only when endoflife.date publishes an end date for every cycle the rule covers. A rule with no date on either side is counted in the bucket below the table, never as a miss.

| Sample | Measured | Agree | Disagree | Agreement |
| --- | ---: | ---: | ---: | ---: |
| All 922 registry rules | 239 | 230 | 9 | 96.2% |
| Ground-truth set (291 distinct rules) | 118 | 111 | 7 | 94.1% |

| Bucket | All registry rules | Ground-truth set |
| --- | ---: | ---: |
| Not a mapped product | 497 | 161 |
| Not a lifecycle event | 166 | 2 |
| No snapshot entry | 0 | 0 |
| No release cycle in range | 6 | 2 |
| No date in the Offing rule | 9 | 3 |
| No end date in endoflife.date | 5 | 5 |

## Where the data differs

A disagreement is a date difference, not a verdict. Both sides' sources are linked; the corpus note decides correctness only where it names an independently checked date (next section).

| Rule | Product / cycles | Offing | endoflife.date | Δ days | In ground truth |
| --- | --- | --- | --- | ---: | --- |
| container.mysql.eol-8.0-and-older | mysql / 3.23, 4.0, 4.1, 5.0, 5.1, 5.5, 5.6, 5.7, 8.0 | 2026-04-21 | 2026-04-30 | -9 | yes |
| container.ruby.eol-3.2-and-older | ruby / 1.9.3, 2.0.0, 2.1, 2.2, 2.3, 2.4, 2.5, 2.6, 2.7, 3.0, 3.1, 3.2 | 2026-04-01 | 2026-03-31 | 1 | yes |
| container.traefik.eol-3.6-and-older | traefik / 1.7, 2.0, 2.1, 2.10, 2.11, 2.2, 2.3, 2.4, 2.5, 2.6, 2.7, 2.8, 2.9, 3.0, 3.1, 3.2, 3.3, 3.4, 3.5, 3.6 | 2026-08-16 | 2026-09-07 | -22 | no |
| elixir.erlang.eol-25 | erlang / 25 | 2025-05-21 | 2025-05-17 | 4 | yes |
| elixir.erlang.eol-26 | erlang / 26 | 2026-05-13 | 2026-05-26 | -13 | yes |
| ruby.runtime.eol-2.5 | ruby / 2.5 | 2021-04-05 | 2021-03-31 | 5 | yes |
| ruby.runtime.eol-2.6 | ruby / 2.6 | 2022-04-12 | 2022-03-31 | 12 | yes |
| ruby.runtime.eol-3.2 | ruby / 3.2 | 2026-04-01 | 2026-03-31 | 1 | yes |
| terraform.cli.end-of-support-1.8 | terraform / 1.8 | 2024-11-27 | 2024-11-26 | 1 | no |

### container.mysql.eol-8.0-and-older

- [Offing rule](https://github.com/velella-sh/offing/blob/main/docs/rules/container.mysql.eol-8.0-and-older.md) · [endoflife.date](https://endoflife.date/mysql)
- [nestjsx/crud docker-compose.yml:21](https://github.com/nestjsx/crud/blob/d6d3c4ebd844d543ab71b494d424660c448a9d42/docker-compose.yml#L21)
- [ForestAdmin/forest-express-sequelize docker-compose.yml:14](https://github.com/ForestAdmin/forest-express-sequelize/blob/2f254a4b2bc598719fc6a82b0af7de15e0dad5cb/docker-compose.yml#L14)
- [ForestAdmin/forest-express-sequelize docker-compose.yml:25](https://github.com/ForestAdmin/forest-express-sequelize/blob/2f254a4b2bc598719fc6a82b0af7de15e0dad5cb/docker-compose.yml#L25)

### container.ruby.eol-3.2-and-older

- [Offing rule](https://github.com/velella-sh/offing/blob/main/docs/rules/container.ruby.eol-3.2-and-older.md) · [endoflife.date](https://endoflife.date/ruby)
- [HariSekhon/Dockerfiles fakes3/Dockerfile:15](https://github.com/HariSekhon/Dockerfiles/blob/b38ac95de8be22e481385ae220ea2949fe24ba51/fakes3/Dockerfile#L15)
- [dvmonroe/sanity-ruby Dockerfile-2.6:1](https://github.com/dvmonroe/sanity-ruby/blob/76100a8d56ed97fb7e445fb70df25078859a2422/Dockerfile-2.6#L1)
- [dvmonroe/sanity-ruby Dockerfile-2.7:1](https://github.com/dvmonroe/sanity-ruby/blob/76100a8d56ed97fb7e445fb70df25078859a2422/Dockerfile-2.7#L1)

### container.traefik.eol-3.6-and-older

- [Offing rule](https://github.com/velella-sh/offing/blob/main/docs/rules/container.traefik.eol-3.6-and-older.md) · [endoflife.date](https://endoflife.date/traefik)
- No pinned corpus repository exercises this rule; it is outside the ground-truth sample.

### elixir.erlang.eol-25

- [Offing rule](https://github.com/velella-sh/offing/blob/main/docs/rules/elixir.erlang.eol-25.md) · [endoflife.date](https://endoflife.date/erlang)
- [collegeimprovements/dotfiles_old .config/nvim/.tool-versions:1](https://github.com/collegeimprovements/dotfiles_old/blob/32b95bf94089418c980349a6f9aa5a5bcc9b76d5/.config/nvim/.tool-versions#L1)
- [smpallen99/coherence .tool-versions:2](https://github.com/smpallen99/coherence/blob/ede75598de6b01ce896d6ec67f0aeac6047ddbd9/.tool-versions#L2)
- [emqx/MQTT-Client-Examples mqtt-client-Elixir/.tool-versions:1](https://github.com/emqx/MQTT-Client-Examples/blob/b9378547037bdb851f6e5648976573398546dcb5/mqtt-client-Elixir/.tool-versions#L1)

### elixir.erlang.eol-26

- [Offing rule](https://github.com/velella-sh/offing/blob/main/docs/rules/elixir.erlang.eol-26.md) · [endoflife.date](https://endoflife.date/erlang)
- [inoas/gleam-elixir-phoenix-liveview-counter .tool-versions:1](https://github.com/inoas/gleam-elixir-phoenix-liveview-counter/blob/5dd4eed72ac0a7c39eccbc90884cbf6b830db427/.tool-versions#L1)
- [inoas/gleam-elixir-phoenix-liveview-counter .tool-versions:2](https://github.com/inoas/gleam-elixir-phoenix-liveview-counter/blob/5dd4eed72ac0a7c39eccbc90884cbf6b830db427/.tool-versions#L2)
- [collegeimprovements/dotfiles_old .tool-versions:1](https://github.com/collegeimprovements/dotfiles_old/blob/32b95bf94089418c980349a6f9aa5a5bcc9b76d5/.tool-versions#L1)

### ruby.runtime.eol-2.5

- [Offing rule](https://github.com/velella-sh/offing/blob/main/docs/rules/ruby.runtime.eol-2.5.md) · [endoflife.date](https://endoflife.date/ruby)
- [ryanto/acts_as_votable .ruby-version:1](https://github.com/ryanto/acts_as_votable/blob/5ac261bac166bce37d046527f9b26425da4dc5b2/.ruby-version#L1)
- [RailsApps/rails_apps_composer .ruby-version:1](https://github.com/RailsApps/rails_apps_composer/blob/b4165ab87cebe5985bc7fa44bf4240fd1ad680f8/.ruby-version#L1)
- [hyperstack-org/hyperstack ruby/examples/tutorials/todos/.ruby-version:1](https://github.com/hyperstack-org/hyperstack/blob/52a06b26d3ab81520bd9c5667367e880dbe90e99/ruby/examples/tutorials/todos/.ruby-version#L1)

### ruby.runtime.eol-2.6

- [Offing rule](https://github.com/velella-sh/offing/blob/main/docs/rules/ruby.runtime.eol-2.6.md) · [endoflife.date](https://endoflife.date/ruby)
- [alabsi91/reanimated-color-picker ExampleLatest/Gemfile.lock:114](https://github.com/alabsi91/reanimated-color-picker/blob/bae423b0319422bc357f1f11f8188c1b8130b28c/ExampleLatest/Gemfile.lock#L114)
- [alabsi91/reanimated-color-picker ExampleOldArch/Gemfile.lock:117](https://github.com/alabsi91/reanimated-color-picker/blob/bae423b0319422bc357f1f11f8188c1b8130b28c/ExampleOldArch/Gemfile.lock#L117)
- [HomeBusProjects/HomeBus deploy/.ruby-version:1](https://github.com/HomeBusProjects/HomeBus/blob/15681fbaf24f3c54b16c9526cdde983a34f96d21/deploy/.ruby-version#L1)

### ruby.runtime.eol-3.2

- [Offing rule](https://github.com/velella-sh/offing/blob/main/docs/rules/ruby.runtime.eol-3.2.md) · [endoflife.date](https://endoflife.date/ruby)
- [imaNNeo/fl_chart example/.ruby-version:1](https://github.com/imaNNeo/fl_chart/blob/ecada9478275e987dbac53c2d16b4fb3f2bcb78e/example/.ruby-version#L1)
- [kidpollo/fullstack-kitchen-sink-2024 .tool-versions:2](https://github.com/kidpollo/fullstack-kitchen-sink-2024/blob/38dddf111e171af5c7126249aee48ce8edf06ba7/.tool-versions#L2)
- [stadacone/orenda .ruby-version:1](https://github.com/stadacone/orenda/blob/feaa6ce97ecebc1bde639624391c2d70e524c680/.ruby-version#L1)

### terraform.cli.end-of-support-1.8

- [Offing rule](https://github.com/velella-sh/offing/blob/main/docs/rules/terraform.cli.end-of-support-1.8.md) · [endoflife.date](https://endoflife.date/terraform)
- No pinned corpus repository exercises this rule; it is outside the ground-truth sample.

## Vendor-checked correctness

11 ground-truth rules carry an independently vendor-checked lifecycle date in the corpus note. Each tool's date is compared with that date, not with the other tool.

| Measure | Offing | endoflife.date |
| --- | ---: | ---: |
| Matches the vendor-checked date | 11 / 11 | 11 / 11 |

| Rule | Product | Vendor-checked date | Offing date | endoflife.date | Offing matches | endoflife.date matches |
| --- | --- | --- | --- | --- | --- | --- |
| database.postgresql.end-of-life-13 | postgresql | 2025-11-13 | 2025-11-13 | 2025-11-13 | yes | yes |
| dotnet.runtime.end-of-support-3.1 | dotnet | 2022-12-13 | 2022-12-13 | 2022-12-13 | yes | yes |
| go.runtime.end-of-support-1.25 | go | 2026-08-19 | 2026-08-19 | 2026-08-19 | yes | yes |
| nodejs.runtime.eol-18 | nodejs | 2025-04-30 | 2025-04-30 | 2025-04-30 | yes | yes |
| php.runtime.eol-7.4 | php | 2022-11-28 | 2022-11-28 | 2022-11-28 | yes | yes |
| python.runtime.eol-3.10-and-older | python | 2026-10-01 | 2026-10-01 | 2026-10-01 | yes | yes |
| python.runtime.eol-3.9-and-older | python | 2025-10-31 | 2025-10-31 | 2025-10-31 | yes | yes |
| ruby.runtime.eol-3.0 | ruby | 2024-04-23 | 2024-04-23 | 2024-04-23 | yes | yes |
| serverless.aws-lambda.python3.8 | aws-lambda | 2024-10-14 | 2024-10-14 | 2024-10-14 | yes | yes |
| shell.powershell.end-of-life-7.1 | powershell | 2022-05-08 | 2022-05-08 | 2022-05-08 | yes | yes |
| terraform.cli.end-of-support-1.13 | terraform | 2026-04-29 | 2026-04-29 | 2026-04-29 | yes | yes |

## Reproduce

One command rebuilds every comparison table and checks it against the committed known result:

```bash
npm ci
npm run comparison:reproduce
```

This page alone can be rebuilt and checked with:

```bash
node dist/benchmarks/comparison/compare-endoflife-date.js          # rewrite this page and endoflife-date.json
node dist/benchmarks/comparison/compare-endoflife-date.js --check  # exit 1 when either file is stale
```

The snapshot was retrieved on 2026-11-06 from https://endoflife.date/api/all.json and the per-product endpoints, which are MIT-licensed; refreshing it is a maintainer action with network access. The comparison itself reads only committed files.
