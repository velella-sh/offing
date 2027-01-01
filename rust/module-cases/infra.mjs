import { mkdtemp, mkdir, writeFile, rm } from "node:fs/promises";
import { readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve, sep } from "node:path";

const rules = JSON.parse(readFileSync(new URL("./infra-rules.json", import.meta.url), "utf8"));

async function withRoot(input, action) {
  let root = input.root ? resolve(input.root) : undefined;
  let temporary;
  if (input.files) {
    root = await mkdtemp(join(tmpdir(), "offing-infra-"));
    temporary = root;
    for (const [name, contents] of Object.entries(input.files)) {
      const target = join(root, name);
      await mkdir(dirname(target), { recursive: true });
      await writeFile(target, contents);
    }
  }
  try {
    return await action(root);
  } finally {
    if (temporary) await rm(temporary, { recursive: true, force: true });
  }
}

function selectedRules(input) {
  if (input.rules !== undefined) return input.rules;
  return input.rulesRef ? rules[input.rulesRef] : undefined;
}

async function detector(input, importOriginal) {
  const supplied = selectedRules(input);
  let detector;
  if (input.detector === "terraform") {
    const mod = await importOriginal("detectors/terraform/index.js");
    detector = supplied ? new mod.TerraformDetector(async () => supplied) : mod.terraformDetector;
  } else if (input.detector === "serverless") {
    const mod = await importOriginal("detectors/serverless/index.js");
    detector = supplied ? new mod.ServerlessDetector(async () => supplied) : mod.serverlessDetector;
  } else if (input.detector === "shell") {
    const mod = await importOriginal("detectors/shell/index.js");
    detector = supplied ? new mod.ShellDetector(async () => supplied) : mod.shellDetector;
  } else if (input.detector === "kubernetes") {
    const mod = await importOriginal("detectors/kubernetes/index.js");
    detector = mod.kubernetesDetector;
  } else if (input.detector === "nix-bazel") {
    const mod = await importOriginal("detectors/nix-bazel.js");
    detector = mod.nixBazelDetector;
  } else {
    throw new Error(`unknown detector ${input.detector}`);
  }
  return withRoot(input, (root) => detector[input.method ?? "scan"]({ root }));
}

function clean(value) {
  if (value === undefined) return undefined;
  if (Array.isArray(value)) return value.map((item) => (item === undefined ? null : clean(item)));
  if (value && typeof value === "object") {
    return Object.fromEntries(
      Object.entries(value)
        .filter(([, item]) => item !== undefined)
        .map(([key, item]) => [key, clean(item)]),
    );
  }
  return value;
}

export async function run(input, importOriginal) {
  return clean(await runRaw(input, importOriginal));
}

async function runRaw(input, importOriginal) {
  const load = (name) => importOriginal(name);
  switch (input.op) {
    case "ci.reference": {
      const { classifyReferences } = await load("detectors/ci-images/reference.js");
      return classifyReferences(input.references);
    }
    case "ci.azure": {
      const { parseAzurePipelines } = await load("detectors/ci-images/parse-azure-pipelines.js");
      return parseAzurePipelines(input.text);
    }
    case "ci.circleci": {
      const { parseCircleci } = await load("detectors/ci-images/parse-circleci.js");
      return parseCircleci(input.text);
    }
    case "ci.gitlab": {
      const { parseGitlabCi } = await load("detectors/ci-images/parse-gitlab-ci.js");
      return parseGitlabCi(input.text);
    }
    case "ci.gitlabRefs": {
      const { gitlabReferences } = await load("detectors/ci-images/parse-gitlab-ci.js");
      return gitlabReferences(input.text);
    }
    case "ci.jenkins": {
      const { parseJenkinsfile } = await load("detectors/ci-images/parse-jenkinsfile.js");
      return parseJenkinsfile(input.text);
    }
    case "ci.bitbucket": {
      const { parseBitbucketPipelines } = await load("detectors/ci-images/parse-yaml-ci.js");
      return parseBitbucketPipelines(input.text);
    }
    case "ci.container": {
      const { parseContainerSteps } = await load("detectors/ci-images/parse-yaml-ci.js");
      return parseContainerSteps(input.text);
    }
    case "ci.buildkite": {
      const { parseBuildkite } = await load("detectors/ci-images/parse-yaml-ci.js");
      return parseBuildkite(input.text);
    }
    case "ci.cloudbuild": {
      const { parseCloudBuild } = await load("detectors/ci-images/parse-yaml-ci.js");
      return parseCloudBuild(input.text);
    }
    case "ci.travis": {
      const { parseTravis } = await load("detectors/ci-images/parse-yaml-ci.js");
      return parseTravis(input.text);
    }
    case "kube.manifest": {
      const { parseManifest } = await load("detectors/kubernetes/parse-manifest.js");
      return parseManifest(input.text);
    }
    case "kube.candidateFiles": {
      const { candidateFiles } = await load("detectors/kubernetes/index.js");
      return withRoot(input, async (root) =>
        (await candidateFiles(root)).map(({ file, kind }) => ({
          file: relative(root, file).split(sep).join("/"),
          kind,
        })),
      );
    }
    case "kube.kustomization": {
      const { parseKustomization } = await load("detectors/kubernetes/parse-kustomize.js");
      return parseKustomization(input.text);
    }
    case "kube.chart": {
      const { parseChart } = await load("detectors/kubernetes/parse-helm.js");
      return parseChart(input.text);
    }
    case "kube.template": {
      const { parseTemplate } = await load("detectors/kubernetes/parse-helm.js");
      return parseTemplate(input.text);
    }
    case "kube.argo": {
      const { parseArgo } = await load("detectors/kubernetes/parse-releases.js");
      return parseArgo(input.text);
    }
    case "kube.helmfile": {
      const { parseHelmfile } = await load("detectors/kubernetes/parse-releases.js");
      return parseHelmfile(input.text);
    }
    case "kube.looksLike": {
      const { looksLikeHelmTemplateOutput } = await load("detectors/kubernetes/index.js");
      return looksLikeHelmTemplateOutput(input.text);
    }
    case "kube.helmRepositoryPurl": {
      const { helmRepositoryPurl } = await load("detectors/kubernetes/index.js");
      return helmRepositoryPurl(input.value);
    }
    case "kube.repositoryAddress": {
      const { repositoryAddress } = await load("detectors/kubernetes/helm-charts.js");
      return repositoryAddress(input.value);
    }
    case "kube.chartVersion": {
      const { chartVersion } = await load("detectors/kubernetes/helm-charts.js");
      return chartVersion(input.value);
    }
    case "kube.chartPublishers": {
      const { chartPublishers } = await load("detectors/kubernetes/helm-charts.js");
      return Object.fromEntries(chartPublishers(input.rules));
    }
    case "kube.chartPurl": {
      const { chartPurl } = await load("detectors/kubernetes/helm-charts.js");
      return chartPurl(input.repository, input.name, new Map(Object.entries(input.publishers)));
    }
    case "tf.file": {
      const { parseTerraformFile } = await load("detectors/terraform/parse-terraform.js");
      return parseTerraformFile(input.text);
    }
    case "tf.legacy": {
      const { parseTerraformLegacy } = await load("detectors/terraform/parse-terraform.js");
      return parseTerraformLegacy(input.text);
    }
    case "tf.managedKubernetes": {
      const { parseManagedKubernetes } = await load("detectors/terraform/kubernetes.js");
      return parseManagedKubernetes(input.text);
    }
    case "tf.lock": {
      const { parseTerraformLock } = await load("detectors/terraform/parse-lock.js");
      return parseTerraformLock(input.text);
    }
    case "tf.plan": {
      const { parseTerraformPlanJson } = await load("detectors/terraform/plan.js");
      return parseTerraformPlanJson(input.text);
    }
    case "tf.jsonStringLines": {
      const { jsonStringLines } = await load("detectors/terraform/plan.js");
      return [...jsonStringLines(input.text).entries()];
    }
    case "tf.planLine": {
      const { jsonStringLines, planDeclarationLine } = await load("detectors/terraform/plan.js");
      return planDeclarationLine(jsonStringLines(input.text), input.declaration);
    }
    case "tf.prepareHcl": {
      const { prepareHcl } = await load("detectors/terraform/hcl.js");
      return prepareHcl(input.text);
    }
    case "tf.isHeredocStart": {
      const { isHeredocStart } = await load("detectors/terraform/hcl.js");
      return isHeredocStart(input.text, input.index);
    }
    case "tf.heredocEnd": {
      const { heredocEnd } = await load("detectors/terraform/hcl.js");
      return heredocEnd(input.text, input.index);
    }
    case "tf.lineAt": {
      const { lineAt } = await load("detectors/terraform/hcl.js");
      return lineAt(input.text, input.offset);
    }
    case "tf.closingBrace": {
      const { closingBrace } = await load("detectors/terraform/hcl.js");
      return closingBrace(input.text, input.openBrace);
    }
    case "tf.directBlocks": {
      const { prepareHcl, directBlocks } = await load("detectors/terraform/hcl.js");
      const hcl = prepareHcl(input.text);
      if (!hcl) return undefined;
      const start = input.start ?? 0;
      const end = input.end ?? hcl.masked.length;
      return directBlocks(hcl, start, end);
    }
    case "tf.stringAttributes": {
      const { prepareHcl, stringAttributes } = await load("detectors/terraform/hcl.js");
      const hcl = prepareHcl(input.text);
      if (!hcl) return undefined;
      const start = input.start ?? 0;
      const end = input.end ?? hcl.masked.length;
      return stringAttributes(hcl, start, end);
    }
    case "tf.attributeValues": {
      const { prepareHcl, attributeValues } = await load("detectors/terraform/hcl.js");
      const hcl = prepareHcl(input.text);
      if (!hcl) return undefined;
      const start = input.start ?? 0;
      const end = input.end ?? hcl.masked.length;
      return attributeValues(hcl, start, end);
    }
    case "db.terraform": {
      const { parseDatabaseTerraform } = await load("detectors/database/parse-terraform.js");
      return parseDatabaseTerraform(input.text);
    }
    case "serverless.template": {
      const { parseTemplate } = await load("detectors/serverless/parse-template.js");
      return parseTemplate(input.text);
    }
    case "serverless.namedFunctions": {
      const { namedFunctions } = await load("detectors/serverless/parse-template.js");
      return namedFunctions(input.text);
    }
    case "serverless.yml": {
      const { parseServerlessYml } = await load("detectors/serverless/parse-serverless-yml.js");
      return parseServerlessYml(input.text);
    }
    case "serverless.app": {
      const { parseAppYaml } = await load("detectors/serverless/parse-serverless-yml.js");
      return parseAppYaml(input.text);
    }
    case "serverless.tf": {
      const { parseTf } = await load("detectors/serverless/parse-tf.js");
      return parseTf(input.text);
    }
    case "serverless.code": {
      const { parseCode } = await load("detectors/serverless/parse-code.js");
      return parseCode(input.fileName, input.text);
    }
    case "serverless.candidatePurls": {
      const { candidatePurls } = await load("detectors/serverless/index.js");
      return candidatePurls(input.identifier, input.platform, input.stack);
    }
    case "shell.powershell": {
      const { parsePowerShell } = await load("detectors/shell/parse-powershell.js");
      return parsePowerShell(input.text);
    }
    case "shell.workflow": {
      const { parseWorkflow } = await load("detectors/shell/parse-workflow.js");
      return parseWorkflow(input.text);
    }
    case "nix.flake": {
      const { parseFlakeLock } = await load("detectors/nix-bazel/parse.js");
      return parseFlakeLock(input.text);
    }
    case "nix.bazelVersion": {
      const { parseBazelVersion } = await load("detectors/nix-bazel/parse.js");
      return parseBazelVersion(input.text);
    }
    case "nix.moduleBazel": {
      const { parseModuleBazel } = await load("detectors/nix-bazel/parse.js");
      return parseModuleBazel(input.text);
    }
    case "detector.inputs": {
      const name = input.detector;
      if (name === "terraform") {
        const { terraformDetector } = await load("detectors/terraform/index.js");
        return terraformDetector.inputs;
      }
      if (name === "serverless") {
        const { serverlessDetector } = await load("detectors/serverless/index.js");
        return serverlessDetector.inputs;
      }
      if (name === "shell") {
        const { shellDetector } = await load("detectors/shell/index.js");
        return shellDetector.inputs;
      }
      if (name === "kubernetes") {
        const { kubernetesDetector } = await load("detectors/kubernetes/index.js");
        return kubernetesDetector.inputs;
      }
      if (name === "nix-bazel") {
        const { nixBazelDetector } = await load("detectors/nix-bazel.js");
        return nixBazelDetector.inputs;
      }
      throw new Error(`unknown detector ${name}`);
    }
    case "detector":
      return detector(input, importOriginal);
    default:
      throw new Error(`unknown infra op ${input.op}`);
  }
}
