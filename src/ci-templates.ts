// Pinned CI templates rendered by `offing init` and documented in the platform guides.
// The static files under templates/ and integrations/ are tested against these renderings.

import type { Severity } from "./domain.js";
import { VERSION } from "./version.js";

export type CiPlatform = "github" | "gitlab" | "bitbucket" | "azure" | "jenkins";

export interface CiPlatformInfo {
  readonly id: CiPlatform;
  readonly label: string;
  /** File or directory whose presence detects the platform. */
  readonly marker: string;
  /** Platform file that holds the scan step when the platform is detected. */
  readonly file: string;
}

export const CI_PLATFORMS: readonly CiPlatformInfo[] = [
  { id: "github", label: "GitHub Actions", marker: ".github", file: ".github/workflows/offing.yml" },
  { id: "gitlab", label: "GitLab CI/CD", marker: ".gitlab-ci.yml", file: ".gitlab-ci.yml" },
  { id: "bitbucket", label: "Bitbucket Pipelines", marker: "bitbucket-pipelines.yml", file: "bitbucket-pipelines.yml" },
  { id: "azure", label: "Azure Pipelines", marker: "azure-pipelines.yml", file: "azure-pipelines.yml" },
  { id: "jenkins", label: "Jenkins", marker: "Jenkinsfile", file: "Jenkinsfile" },
];

const TEMPLATES: Record<CiPlatform, string> = {
  github: `# Copy this file and offing.properties.json into workflow-templates/ in the
# organization's .github repository to offer Offing in the New workflow gallery.
# For one repository, copy it to .github/workflows/offing.yml.

name: Offing

on:
  pull_request:
  push:
    branches: [{{BRANCH}}]
  schedule:
    - cron: "0 4 * * 1"
  workflow_dispatch:
    inputs:
      image:
        description: Image archive under the repository or image:<ref> from Docker to scan instead of the checkout
        type: string
        default: ""

permissions:
  contents: read

jobs:
  lifecycle:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7
        with:
          persist-credentials: false
      - uses: velella-sh/offing@v{{VERSION}}
        with:
          fail-on-severity: {{GATE}}
          fail-on-eol: "true"
          fail-within: "30"
          image: \${{ github.event.inputs.image }}
          upload-report: "false"
`,
  gitlab: `include:
  - component: $CI_SERVER_FQDN/<group>/<project>/offing@{{VERSION}}
    inputs:
      fail_on_severity: {{GATE}}
`,
  bitbucket: `# Offing lifecycle scan using the pinned Offing Docker image.
# Override OFFING_PATH, OFFING_FAIL_ON, OFFING_FAIL_ON_EOL, OFFING_FAIL_WITHIN, or OFFING_SCAN_IMAGE
# with repository variables. OFFING_SCAN_IMAGE is an image archive under the clone (for example
# image.tar) scanned with the same gates.
pipelines:
  default:
    - step:
        name: Offing lifecycle scan
        image: docker:27-cli
        services:
          - docker
        script:
          - |
            set -u
            if [ -n "\${OFFING_SCAN_IMAGE:-}" ]; then
              case "\${OFFING_SCAN_IMAGE:-}" in
                image:*)
                  echo "OFFING_SCAN_IMAGE must be an image archive under the clone; image:<ref> is not available inside the Offing container." >&2
                  exit 2
                  ;;
              esac
            fi
            image="ghcr.io/velella-sh/offing:{{VERSION}}"
            path="\${OFFING_PATH:-.}"
            fail_on="\${OFFING_FAIL_ON:-{{GATE}}}"
            fail_on_eol="\${OFFING_FAIL_ON_EOL:-true}"
            fail_within="\${OFFING_FAIL_WITHIN:-30}"
            gate_args="--fail-on $fail_on"
            if [ "$fail_on_eol" = "true" ]; then gate_args="$gate_args --fail-on-eol"; fi
            if [ -n "$fail_within" ]; then gate_args="$gate_args --fail-within $fail_within"; fi
            status=0
            # The reports are written before the gate is applied, so they are kept even when the step fails.
            docker run --rm --network none -v "$BITBUCKET_CLONE_DIR:/workspace:ro" "$image" \\
              scan "/workspace/\${path#./}" $gate_args --json > offing-report.json || status=$?
            if [ -n "\${OFFING_SCAN_IMAGE:-}" ]; then
              target="/workspace/\${path#./}/\${OFFING_SCAN_IMAGE#./}"
              docker run --rm --network none -v "$BITBUCKET_CLONE_DIR:/workspace:ro" "$image" \\
                scan --image "$target" $gate_args --json > offing-image-report.json || status=$?
            fi
            exit "$status"
        artifacts:
          - offing-report.json
          - offing-image-report.json
`,
  azure: `# Offing lifecycle scan as an Azure Pipelines step template.
#
# Usage, after copying this file into the repository:
#   steps:
#     - template: integrations/azure-pipelines/offing.yml
#       parameters:
#         failOn: high
#
# The step runs the pinned Offing Docker image on a Docker-enabled agent; Microsoft-hosted Ubuntu
# agents include Docker. The scan uses no network and reads the checked-out repository.

parameters:
  - name: path
    displayName: Repository root or subdirectory to scan
    type: string
    default: .
  - name: failOn
    displayName: Lowest severity that fails the step (none, info, low, medium, high, or critical)
    type: string
    default: {{GATE}}
    values:
      - none
      - info
      - low
      - medium
      - high
      - critical
  - name: failOnEol
    displayName: Fail on known deadlines on or before the current UTC date
    type: boolean
    default: false
  - name: failWithin
    displayName: Fail on known future deadlines within this many whole days (0 to 3650)
    type: string
    default: ""
  - name: scanImage
    displayName: Optional image archive under path to scan with the same gate
    type: string
    default: ""
  - name: dataVersion
    displayName: Lifecycle data to scan with — "bundled" for the data shipped with the CLI release, or a bundle version such as 2026.10.01 already in the agent's cache
    type: string
    default: bundled
  - name: version
    displayName: Version of the offing Docker image to run
    type: string
    default: {{VERSION}}
  - name: reportName
    displayName: File name of the JUnit report published to the Tests tab
    type: string
    default: offing-junit.xml

steps:
  - bash: |
      set -u
      if [ -n "\${OFFING_SCAN_IMAGE:-}" ]; then
        case "\${OFFING_SCAN_IMAGE:-}" in
          image:*)
            echo "scanImage must be an image archive under path; image:<ref> is not available inside the Offing container." >&2
            exit 2
            ;;
        esac
      fi
      image="ghcr.io/velella-sh/offing:\${OFFING_VERSION}"
      path="\${OFFING_PATH#./}"
      gate_args=(--fail-on "\${OFFING_FAIL_ON}" --data-version "\${OFFING_DATA_VERSION}")
      if [ "\${OFFING_FAIL_ON_EOL}" = "True" ] || [ "\${OFFING_FAIL_ON_EOL}" = "true" ]; then
        gate_args+=(--fail-on-eol)
      fi
      if [ -n "\${OFFING_FAIL_WITHIN}" ]; then
        gate_args+=(--fail-within "\${OFFING_FAIL_WITHIN}")
      fi
      status=0
      # The JUnit report is written before the gate is applied, so it publishes even when the step fails.
      docker run --rm --network none -v "\${OFFING_WORKSPACE}:/workspace:ro" "$image" \\
        scan "/workspace/\${path}" "\${gate_args[@]}" --format junit > "\${OFFING_REPORT}" || status=$?
      if [ -n "\${OFFING_SCAN_IMAGE}" ]; then
        target="/workspace/\${path}/\${OFFING_SCAN_IMAGE#./}"
        docker run --rm --network none -v "\${OFFING_WORKSPACE}:/workspace:ro" "$image" \\
          scan --image "$target" "\${gate_args[@]}" --format junit > offing-image-junit.xml || status=$?
      fi
      exit "$status"
    displayName: Offing lifecycle scan
    env:
      OFFING_PATH: \${{ parameters.path }}
      OFFING_FAIL_ON: \${{ parameters.failOn }}
      OFFING_FAIL_ON_EOL: \${{ parameters.failOnEol }}
      OFFING_FAIL_WITHIN: \${{ parameters.failWithin }}
      OFFING_SCAN_IMAGE: \${{ parameters.scanImage }}
      OFFING_DATA_VERSION: \${{ parameters.dataVersion }}
      OFFING_VERSION: \${{ parameters.version }}
      OFFING_REPORT: \${{ parameters.reportName }}
      OFFING_WORKSPACE: $(Build.SourcesDirectory)
  - task: PublishTestResults@2
    displayName: Publish Offing findings as test results
    condition: succeededOrFailed()
    inputs:
      testResultsFormat: JUnit
      testResultsFiles: \${{ parameters.reportName }}
      testRunTitle: Offing lifecycle scan
      failTaskOnFailedTests: false
  - \${{ if ne(parameters.scanImage, '') }}:
      - task: PublishTestResults@2
        displayName: Publish Offing image findings as test results
        condition: succeededOrFailed()
        inputs:
          testResultsFormat: JUnit
          testResultsFiles: offing-image-junit.xml
          testRunTitle: Offing image lifecycle scan
          failTaskOnFailedTests: false
`,
  jenkins: `// Offing lifecycle scan using the pinned Offing Docker image.
// The Jenkins agent needs Docker installed. Override the parameters in the job to change the
// gate, path, or optional container image archive to scan.
pipeline {
  agent any
  parameters {
    string(name: 'OFFING_PATH', defaultValue: '.', description: 'Repository root or subdirectory to scan')
    string(name: 'OFFING_FAIL_ON', defaultValue: '{{GATE}}', description: 'Lowest severity that fails the build')
    booleanParam(name: 'OFFING_FAIL_ON_EOL', defaultValue: true, description: 'Fail on known deadlines on or before today')
    string(name: 'OFFING_FAIL_WITHIN', defaultValue: '30', description: 'Fail on known future deadlines within this many whole days')
    string(name: 'OFFING_SCAN_IMAGE', defaultValue: '', description: 'Optional image archive under the workspace')
  }
  stages {
    stage('Offing lifecycle scan') {
      steps {
        sh '''
          set -u
          if [ -n "\${OFFING_SCAN_IMAGE:-}" ]; then
            case "\${OFFING_SCAN_IMAGE:-}" in
              image:*)
                echo "OFFING_SCAN_IMAGE must be an image archive under the workspace; image:<ref> is not available inside the Offing container." >&2
                exit 2
                ;;
            esac
          fi
          image="ghcr.io/velella-sh/offing:{{VERSION}}"
          path="\${OFFING_PATH#./}"
          gate_args="--fail-on $OFFING_FAIL_ON"
          if [ "$OFFING_FAIL_ON_EOL" = "true" ] || [ "$OFFING_FAIL_ON_EOL" = "True" ]; then gate_args="$gate_args --fail-on-eol"; fi
          if [ -n "$OFFING_FAIL_WITHIN" ]; then gate_args="$gate_args --fail-within $OFFING_FAIL_WITHIN"; fi
          status=0
          # The reports are written before the gate is applied, so they are kept even when the build fails.
          docker run --rm --network none -v "$WORKSPACE:/workspace:ro" "$image" \\
            scan "/workspace/\${path}" $gate_args --format junit > offing-report.xml || status=$?
          if [ -n "$OFFING_SCAN_IMAGE" ]; then
            target="/workspace/\${path}/\${OFFING_SCAN_IMAGE#./}"
            docker run --rm --network none -v "$WORKSPACE:/workspace:ro" "$image" \\
              scan --image "$target" $gate_args --format junit > offing-image-report.xml || status=$?
          fi
          exit "$status"
        '''
      }
      post {
        always {
          junit allowEmptyResults: true, testResults: 'offing-report.xml,offing-image-report.xml'
        }
      }
    }
  }
}
`,
};

/** Render the pinned template for one CI platform, with the severity gate and version filled in. */
export function ciTemplate(platform: CiPlatform, gate: Severity, branch = "main"): string {
  return TEMPLATES[platform]
    .replaceAll("{{VERSION}}", VERSION)
    .replaceAll("{{GATE}}", gate)
    .replaceAll("{{BRANCH}}", branch);
}
