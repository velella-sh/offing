# O18-09 conformance

`tests/universal-ci-gate-parity.test.ts` exercises the compiled public CLI,
GitHub Action entry point, and GitLab CLI adapter against one history.
`tests/universal-ci-gate-refs.test.ts` checks provider event inputs and missing
history with a real shallow checkout. The generic CI path uses explicit
commit IDs for all of the following fixtures.

| Platform | Verified interface | Native adapter |
| --- | --- | --- |
| Azure Pipelines | Generic explicit refs | No native gate in this release |
| Jenkins | Generic explicit refs | No native gate in this release |
| CircleCI | Generic explicit refs | No native gate in this release |
| Bitbucket Pipelines | Generic explicit refs | No native gate in this release |
| Buildkite | Generic explicit refs | No native gate in this release |

Run the external verifier against the installed package in a clean directory.

```sh
git rev-parse HEAD
npm pack
sha256sum velella-offing-*.tgz
candidate="$(mktemp -d)"
npm install --prefix "$candidate" /absolute/path/to/velella-offing-0.1.7.tgz
node docs/spec/universal-ci-gate/v1/conformance.mjs \
  "$candidate/node_modules/@velella/offing/dist/src/cli.js"
```

Record the checkout SHA, package hash, Ebb data version, compared commits,
observed decisions and exits. For a hosted run, use a workflow that pins the
candidate Action revision or a GitLab project that installs the candidate
package. In GitLab, validate the expanded pipeline under `glab ci lint --dry-run --include-jobs .gitlab-ci.yml`. Then run detached MR, merged-result and merge-train
pipelines and retain the job and artifact links. Hosted and published-package
verification are separate from the local fixture run.
