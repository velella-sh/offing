#!/bin/sh
set -eu

: "${OFFING_CANDIDATE_CLI:?Set the absolute path to the unpacked CLI entry point}"
: "${OFFING_CANDIDATE_ACTION:?Set the absolute path to the candidate Action bundle entry point}"
export OFFING_CANDIDATE_CLI OFFING_CANDIDATE_ACTION

node --test \
  dist/tests/upgrade-completeness-cli.test.js \
  dist/tests/merge-result-conformance.test.js \
  dist/tests/actions-lockfile-scan.test.js \
  dist/tests/workflow-version-consistency-acceptance.test.js \
  dist/tests/upgrade-completeness-runtimes.test.js \
  dist/tests/fix-outcome-cli.test.js \
  dist/tests/fix-outcome-metrics.test.js \
  dist/tests/fix-outcome-verify.test.js \
  dist/tests/required-check-doctor.test.js \
  dist/tests/required-check-install-template.test.js \
  dist/tests/dependency-bot-companion-action.test.js
