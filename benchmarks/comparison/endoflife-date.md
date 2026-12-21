# Offing measured against endoflife.date

<!-- Result record. The command in README.md rewrites this page; endoflife-date.json is the data. -->

This page applies the protocol in [the comparison method](../docs/COMPARISON_METHOD.md) to the endoflife.date product data. It compares product coverage and the lifecycle dates both sides publish, using the pinned corpus as the sample. Results are published as they are, including where Offing loses.

* Snapshot: 2026-11-06, 44 products with 835 release cycles.
* Offing: 4387 registry rules across 3031 product families.
* Ground truth: 1657 repositories, 13723 expected findings, 515 distinct rules.

## Product coverage

| Measure | Value |
| --- | ---: |
| endoflife.date products in the snapshot | 489 |
| Offing registry rules | 4387 |
| Offing product families (distinct purls) | 3031 |
| Families mapped to an endoflife.date product | 94 |
| endoflife.date products with at least one Offing rule | 35 |
| endoflife.date products with no Offing rule | 454 |

The coverage gap runs both ways: endoflife.date is broader across products, while Offing covers families endoflife.date does not model. The families below are not a win or a loss; they are outside the comparison because the other side publishes no release cycle for them.

| Reason | Families | Rules | Examples |
| --- | ---: | ---: | --- |
| `package-level` | 1621 | 1950 | pkg:cargo/adler, pkg:cargo/aes-ctr, pkg:cargo/ansi_term, pkg:cargo/atty, pkg:cargo/failure |
| `no-product` | 917 | 1354 | pkg:apk/alpine/apt, pkg:apk/alpine/bash, pkg:apk/alpine/coreutils, pkg:apk/alpine/dpkg, pkg:apk/alpine/findutils |
| `github-actions` | 108 | 368 | pkg:generic/github-actions/add-path, pkg:generic/github-actions/save-state, pkg:generic/github-actions/set-env, pkg:generic/github-actions/set-output, pkg:github/8398a7/action-slack |
| `api-retirement` | 198 | 206 | pkg:generic/helm-repository/incubator, pkg:generic/helm-repository/stable, pkg:generic/kubernetes/admissionregistration.k8s.io/MutatingWebhookConfiguration, pkg:generic/kubernetes/admissionregistration.k8s.io/ValidatingWebhookConfiguration, pkg:generic/kubernetes/apiextensions.k8s.io/CustomResourceDefinition |
| `managed-runtime` | 75 | 86 | pkg:generic/azure-app-service/dotnet, pkg:generic/azure-app-service/dotnet-isolated, pkg:generic/azure-app-service/java, pkg:generic/azure-app-service/node, pkg:generic/azure-app-service/php |
| `different-support-model` | 2 | 25 | pkg:generic/azure-aks, pkg:generic/google-gke |
| `toolchain-policy` | 6 | 8 | pkg:generic/cmake, pkg:generic/cmake-generator/visual-studio-12-2013, pkg:generic/cmake-generator/visual-studio-14-2015, pkg:generic/cmake-module/cmake-find-frameworks, pkg:generic/cmake-module/find-gdal |
| `store-policy` | 2 | 7 | pkg:generic/android/targetSdk, pkg:maven/com.android.billingclient/billing |
| `app-store-policy` | 3 | 6 | pkg:generic/ios, pkg:generic/ios-sdk, pkg:generic/xcode |
| `ci-image-retirement` | 3 | 5 | pkg:generic/azure-pipelines/macos-image, pkg:generic/azure-pipelines/ubuntu-image, pkg:generic/azure-pipelines/windows-image |
| `different-cycle-model` | 1 | 3 | pkg:generic/aws-aurora/mysql |
| `dockerfile-format` | 1 | 2 | pkg:generic/dockerfile |

### Coverage and agreement by product

| Product | Offing rules | Offing families | endoflife.date cycles | Measured | Agree | Disagree |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| alpine-linux | 7 | 2 | 32 | 7 | 7 | 0 |
| amazon-aurora-postgresql | 49 | 1 | 8 | 8 | 8 | 0 |
| amazon-eks | 14 | 1 | 20 | 7 | 7 | 0 |
| amazon-elasticache-redis | 3 | 1 | 4 | 3 | 3 | 0 |
| amazon-linux | 3 | 1 | 17 | 2 | 2 | 0 |
| amazon-rds-mysql | 18 | 1 | 18 | 3 | 3 | 0 |
| amazon-rds-postgresql | 33 | 1 | 10 | 10 | 9 | 1 |
| apache-couchdb | 1 | 1 | 4 | 0 | 0 | 0 |
| aws-lambda | 52 | 52 | 52 | 50 | 49 | 1 |
| azure-database-for-mysql | 4 | 1 | 3 | 2 | 2 | 0 |
| azure-database-for-postgresql | 13 | 1 | 8 | 9 | 9 | 0 |
| caddy | 1 | 1 | 2 | 1 | 1 | 0 |
| centos | 1 | 1 | 4 | 1 | 1 | 0 |
| clickhouse | 1 | 1 | 22 | 0 | 0 | 0 |
| couchbase-server | 1 | 1 | 22 | 1 | 0 | 1 |
| debian | 12 | 2 | 18 | 6 | 6 | 0 |
| dotnet | 16 | 1 | 13 | 13 | 13 | 0 |
| drupal | 1 | 1 | 21 | 1 | 1 | 0 |
| go | 9 | 2 | 18 | 7 | 7 | 0 |
| mariadb | 9 | 2 | 30 | 9 | 9 | 0 |
| mongodb | 24 | 1 | 33 | 24 | 24 | 0 |
| mysql | 6 | 2 | 23 | 6 | 4 | 2 |
| nodejs | 2 | 1 | 26 | 1 | 1 | 0 |
| php | 18 | 2 | 23 | 11 | 11 | 0 |
| phpmyadmin | 1 | 1 | 13 | 1 | 1 | 0 |
| postgresql | 18 | 2 | 32 | 15 | 15 | 0 |
| python | 2 | 1 | 18 | 2 | 2 | 0 |
| redis | 9 | 1 | 12 | 6 | 6 | 0 |
| rhel | 8 | 1 | 7 | 1 | 1 | 0 |
| ruby | 2 | 1 | 15 | 2 | 1 | 1 |
| scala | 8 | 1 | 15 | 6 | 5 | 1 |
| sles | 4 | 1 | 25 | 3 | 3 | 0 |
| traefik | 1 | 1 | 21 | 1 | 1 | 0 |
| ubuntu | 15 | 2 | 45 | 7 | 2 | 5 |
| zookeeper | 1 | 1 | 6 | 1 | 0 | 1 |

## Date agreement

A cycle is measured only when endoflife.date publishes an end date for every cycle the rule covers. A rule with no date on either side is counted in the bucket below the table, never as a miss.

| Sample | Measured | Agree | Disagree | Agreement |
| --- | ---: | ---: | ---: | ---: |
| All 4387 registry rules | 227 | 214 | 13 | 94.3% |
| Ground-truth set (515 distinct rules) | 85 | 78 | 7 | 91.8% |

| Bucket | All registry rules | Ground-truth set |
| --- | ---: | ---: |
| Not a mapped product | 4020 | 425 |
| Not a lifecycle event | 51 | 0 |
| No snapshot entry | 0 | 0 |
| No release cycle in range | 79 | 0 |
| No date in the Offing rule | 4 | 2 |
| No end date in endoflife.date | 6 | 3 |

## Where the data differs

A disagreement is a date difference, not a verdict. Both sides' sources are linked; the corpus note decides correctness only where it names an independently checked date (next section).

| Rule | Product / cycles | Offing | endoflife.date | Δ days | In ground truth |
| --- | --- | --- | --- | ---: | --- |
| container.couchbase.eol-7.2-and-older | couchbase-server / 1.8, 2.0, 2.1, 2.2, 2.5, 3.0, 3.1, 4.0, 4.1, 4.5, 4.6, 5.0, 5.1, 5.5, 6.0, 6.5, 6.6, 7.0, 7.1, 7.2 | 2026-08-01 | 2026-07-31 | 1 | no |
| container.host-ubuntu.eol-22.04 | ubuntu / 22.04 | 2027-05-31 | 2027-06-01 | -1 | no |
| container.host-ubuntu.eol-22.04-and-older | ubuntu / 10.04, 10.10, 11.04, 11.10, 12.04, 12.10, 13.04, 13.10, 14.04, 14.10, 15.04, 15.10, 16.04, 16.10, 17.04, 17.10, 18.04, 18.10, 19.04, 19.10, 20.04, 20.10, 21.04, 21.10, 4.10, 5.04, 5.10, 6.06, 6.10, 7.04, 7.10, 8.04, 8.10, 9.04, 9.10 | 2025-05-29 | 2025-05-31 | -2 | no |
| container.host-ubuntu.eol-26.04 | ubuntu / 26.04 | 2031-05-31 | 2031-05-29 | 2 | no |
| container.host-ubuntu.eol-26.10 | ubuntu / 26.10 | 2027-07-31 | 2027-07-01 | 30 | no |
| container.mysql.eol-8.0-and-older | mysql / 3.23, 4.0, 4.1, 5.0, 5.1, 5.5, 5.6, 5.7, 8.0 | 2026-04-21 | 2026-04-30 | -9 | yes |
| container.ruby.eol-3.2-and-older | ruby / 1.9.3, 2.0.0, 2.1, 2.2, 2.3, 2.4, 2.5, 2.6, 2.7, 3.0, 3.1, 3.2 | 2026-04-01 | 2026-03-31 | 1 | yes |
| container.ubuntu.eol-20.04-and-older | ubuntu / 10.04, 10.10, 11.04, 11.10, 12.04, 12.10, 13.04, 13.10, 14.04, 14.10, 15.04, 15.10, 16.04, 16.10, 17.04, 17.10, 18.04, 18.10, 19.04, 19.10, 20.04, 4.10, 5.04, 5.10, 6.06, 6.10, 7.04, 7.10, 8.04, 8.10, 9.04, 9.10 | 2025-05-29 | 2025-05-31 | -2 | yes |
| container.zookeeper.eol-3.7-and-older | zookeeper / 3.4, 3.5, 3.6, 3.7 | 2024-02-02 | 2024-01-19 | 14 | yes |
| database.aws-rds-postgres.end-of-support-10 | amazon-rds-postgresql / 10 | 2023-04-17 | 2023-04-30 | -13 | no |
| database.mysql.end-of-life-5.6 | mysql / 5.6 | 2021-02-01 | 2021-02-28 | -27 | yes |
| scala.runtime.eos-3.0-3.2 | scala / 3.0, 3.1, 3.2 | 2023-05-30 | 2023-05-23 | 7 | yes |
| serverless.aws-lambda.nodejs22.x | aws-lambda / nodejs22.x | 2027-05-30 | 2027-04-30 | 30 | yes |

### container.couchbase.eol-7.2-and-older

- [Offing rule](https://velella.sh/ebb/rules/container-couchbase-eol-7-2-and-older/) · [endoflife.date](https://endoflife.date/couchbase-server)
- No pinned corpus repository exercises this rule; it is outside the ground-truth sample.

### container.host-ubuntu.eol-22.04

- [Offing rule](https://velella.sh/ebb/rules/container-host-ubuntu-eol-22-04/) · [endoflife.date](https://endoflife.date/ubuntu)
- No pinned corpus repository exercises this rule; it is outside the ground-truth sample.

### container.host-ubuntu.eol-22.04-and-older

- [Offing rule](https://velella.sh/ebb/rules/container-host-ubuntu-eol-22-04-and-older/) · [endoflife.date](https://endoflife.date/ubuntu)
- No pinned corpus repository exercises this rule; it is outside the ground-truth sample.

### container.host-ubuntu.eol-26.04

- [Offing rule](https://velella.sh/ebb/rules/container-host-ubuntu-eol-26-04/) · [endoflife.date](https://endoflife.date/ubuntu)
- No pinned corpus repository exercises this rule; it is outside the ground-truth sample.

### container.host-ubuntu.eol-26.10

- [Offing rule](https://velella.sh/ebb/rules/container-host-ubuntu-eol-26-10/) · [endoflife.date](https://endoflife.date/ubuntu)
- No pinned corpus repository exercises this rule; it is outside the ground-truth sample.

### container.mysql.eol-8.0-and-older

- [Offing rule](https://velella.sh/ebb/rules/container-mysql-eol-8-0-and-older/) · [endoflife.date](https://endoflife.date/mysql)
- [nestjsx/crud docker-compose.yml:21](https://github.com/nestjsx/crud/blob/d6d3c4ebd844d543ab71b494d424660c448a9d42/docker-compose.yml#L21)
- [ForestAdmin/forest-express-sequelize docker-compose.yml:14](https://github.com/ForestAdmin/forest-express-sequelize/blob/2f254a4b2bc598719fc6a82b0af7de15e0dad5cb/docker-compose.yml#L14)
- [ForestAdmin/forest-express-sequelize docker-compose.yml:25](https://github.com/ForestAdmin/forest-express-sequelize/blob/2f254a4b2bc598719fc6a82b0af7de15e0dad5cb/docker-compose.yml#L25)

### container.ruby.eol-3.2-and-older

- [Offing rule](https://velella.sh/ebb/rules/container-ruby-eol-3-2-and-older/) · [endoflife.date](https://endoflife.date/ruby)
- [HariSekhon/Dockerfiles fakes3/Dockerfile:15](https://github.com/HariSekhon/Dockerfiles/blob/b38ac95de8be22e481385ae220ea2949fe24ba51/fakes3/Dockerfile#L15)
- [dvmonroe/sanity-ruby Dockerfile-2.6:1](https://github.com/dvmonroe/sanity-ruby/blob/76100a8d56ed97fb7e445fb70df25078859a2422/Dockerfile-2.6#L1)
- [dvmonroe/sanity-ruby Dockerfile-2.7:1](https://github.com/dvmonroe/sanity-ruby/blob/76100a8d56ed97fb7e445fb70df25078859a2422/Dockerfile-2.7#L1)

### container.ubuntu.eol-20.04-and-older

- [Offing rule](https://velella.sh/ebb/rules/container-ubuntu-eol-20-04-and-older/) · [endoflife.date](https://endoflife.date/ubuntu)
- [BabitMF/bmf docker/Dockerfile:1](https://github.com/BabitMF/bmf/blob/5c8d302a468085b853613f026876c39d920ee20e/docker/Dockerfile#L1)
- [BabitMF/bmf docker/Dockerfile.cpu:1](https://github.com/BabitMF/bmf/blob/5c8d302a468085b853613f026876c39d920ee20e/docker/Dockerfile.cpu#L1)
- [HariSekhon/Dockerfiles appveyor-ubuntu/Dockerfile:15](https://github.com/HariSekhon/Dockerfiles/blob/b38ac95de8be22e481385ae220ea2949fe24ba51/appveyor-ubuntu/Dockerfile#L15)

### container.zookeeper.eol-3.7-and-older

- [Offing rule](https://velella.sh/ebb/rules/container-zookeeper-eol-3-7-and-older/) · [endoflife.date](https://endoflife.date/zookeeper)
- [spark-jobserver/spark-jobserver docker-setups/hdfs_with_zookeeper/docker-compose.yml:26](https://github.com/spark-jobserver/spark-jobserver/blob/f58280bbe4ecfef110bdf425f5aafccfbaa1bdba/docker-setups/hdfs_with_zookeeper/docker-compose.yml#L26)

### database.aws-rds-postgres.end-of-support-10

- [Offing rule](https://velella.sh/ebb/rules/database-aws-rds-postgres-end-of-support-10/) · [endoflife.date](https://endoflife.date/amazon-rds-postgresql)
- No pinned corpus repository exercises this rule; it is outside the ground-truth sample.

### database.mysql.end-of-life-5.6

- [Offing rule](https://velella.sh/ebb/rules/database-mysql-end-of-life-5-6/) · [endoflife.date](https://endoflife.date/mysql)
- [ForestAdmin/forest-express-sequelize docker-compose.yml:14](https://github.com/ForestAdmin/forest-express-sequelize/blob/2f254a4b2bc598719fc6a82b0af7de15e0dad5cb/docker-compose.yml#L14)
- [weltraumpirat/hexagonal_ddd docker/docker-compose.yml:4](https://github.com/weltraumpirat/hexagonal_ddd/blob/a1bbdc5da7406f047269d270969ed9750bb92fa8/docker/docker-compose.yml#L4)

### scala.runtime.eos-3.0-3.2

- [Offing rule](https://velella.sh/ebb/rules/scala-runtime-eos-3-0-3-2/) · [endoflife.date](https://endoflife.date/scala)
- [kinsta/hello-world-scala build.sbt:1](https://github.com/kinsta/hello-world-scala/blob/ad96512bdc0b7ece594267bba388ba45d5e5c367/build.sbt#L1)
- [rockthejvm/udemy-scala-advanced build.sbt:5](https://github.com/rockthejvm/udemy-scala-advanced/blob/1f06e20443b8d211b78d7aae4abedee02cec3095/build.sbt#L5)

### serverless.aws-lambda.nodejs22.x

- [Offing rule](https://velella.sh/ebb/rules/serverless-aws-lambda-nodejs22-x/) · [endoflife.date](https://endoflife.date/aws-lambda)
- [serverless/examples mcp/custom/express-web-adapter/serverless.yml:10](https://github.com/serverless/examples/blob/71d6720f68e1f25ee02bbef7c3e843591870639a/mcp/custom/express-web-adapter/serverless.yml#L10)
- [serverless/examples mcp/custom/function-url/serverless.yml:10](https://github.com/serverless/examples/blob/71d6720f68e1f25ee02bbef7c3e843591870639a/mcp/custom/function-url/serverless.yml#L10)
- [serverless/examples mcp/custom/hono/serverless.yml:10](https://github.com/serverless/examples/blob/71d6720f68e1f25ee02bbef7c3e843591870639a/mcp/custom/hono/serverless.yml#L10)

## Vendor-checked correctness

5 ground-truth rules carry an independently vendor-checked lifecycle date in the corpus note. Each tool's date is compared with that date, not with the other tool.

| Measure | Offing | endoflife.date |
| --- | ---: | ---: |
| Matches the vendor-checked date | 5 / 5 | 5 / 5 |

| Rule | Product | Vendor-checked date | Offing date | endoflife.date | Offing matches | endoflife.date matches |
| --- | --- | --- | --- | --- | --- | --- |
| database.postgresql.end-of-life-13 | postgresql | 2025-11-13 | 2025-11-13 | 2025-11-13 | yes | yes |
| dotnet.runtime.end-of-support-3.1 | dotnet | 2022-12-13 | 2022-12-13 | 2022-12-13 | yes | yes |
| go.runtime.end-of-support-1.25 | go | 2026-08-19 | 2026-08-19 | 2026-08-19 | yes | yes |
| php.runtime.eol-7.4 | php | 2022-11-28 | 2022-11-28 | 2022-11-28 | yes | yes |
| serverless.aws-lambda.python3.8 | aws-lambda | 2024-10-14 | 2024-10-14 | 2024-10-14 | yes | yes |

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
