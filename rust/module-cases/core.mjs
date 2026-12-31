function reviveFunctions(value) {
  if (
    value &&
    typeof value === "object" &&
    !Array.isArray(value) &&
    Object.keys(value).length === 1 &&
    value.$function === true
  ) {
    return () => [];
  }
  if (Array.isArray(value)) return value.map(reviveFunctions);
  if (value && typeof value === "object") {
    return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, reviveFunctions(item)]));
  }
  return value;
}

function pathText(value) {
  return typeof value === "string" ? value.replaceAll("\\", "/") : value;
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
  const load = (name) => importOriginal(`${name}.js`);
  switch (input.op) {
    case "version":
      return (await load("version")).VERSION;
    case "jsonc.strip": {
      const { stripJsonc } = await load("jsonc");
      return stripJsonc(input.text);
    }
    case "paths.toPosix": {
      const { toPosixPath } = await load("paths");
      return toPosixPath(input.path, input.separator);
    }
    case "paths.child": {
      const { childPosixPath } = await load("paths");
      return childPosixPath(input.prefix, input.name);
    }
    case "paths.relative": {
      const { relativePosix } = await load("paths");
      if (typeof input.cwd === "string") {
        const original = process.cwd;
        process.cwd = () => input.cwd;
        try {
          return relativePosix(input.root, input.target);
        } finally {
          process.cwd = original;
        }
      }
      return relativePosix(input.root, input.target);
    }
    case "jsonLines.read": {
      const { readJsonLines, member } = await load("detectors/json-lines");
      const node = readJsonLines(input.text, { comments: input.comments === true });
      if (node === undefined) return undefined;
      if (input.key === undefined) return node;
      return member(node, input.key) ?? undefined;
    }
    case "image.parse": {
      const { parseImageReference } = await load("detectors/container/parse-image");
      return parseImageReference(input.value);
    }
    case "vcpkg.parse": {
      const { parseVcpkgJson } = await load("detectors/cpp/parse-vcpkg");
      return parseVcpkgJson(input.text);
    }
    case "jdk": {
      const mod = await load("detectors/java/jdk-version");
      if (input.mode === "parse") return mod.parseJdkVersion(input.text);
      if (input.mode === "dynamic") return mod.isDynamicVersion(input.text);
      if (input.mode === "rule") return mod.jdkRuleVersion(input.major);
      return mod.jdkDeclaration(input.role, input.text, input.line);
    }
    case "goMod.parse": {
      const { parseGoMod } = await load("detectors/go/parse-go-mod");
      return parseGoMod(input.text);
    }
    case "goWork.parse": {
      const { parseGoWork } = await load("detectors/go/parse-go-work");
      return parseGoWork(input.text);
    }
    case "goWork.uses": {
      const { goWorkUses } = await load("detectors/go/parse-go-work");
      return goWorkUses(input.text);
    }
    case "apiVersion": {
      const mod = await load("detectors/kubernetes/api-version");
      if (input.mode === "split") return mod.splitApiVersion(input.value);
      if (input.mode === "kind") return mod.isKind(input.value);
      return mod.ruleVersion(input.value);
    }
    case "tomlLines": {
      const mod = await load("detectors/rust/toml-lines");
      if (input.mode === "strip") return mod.stripComment(input.text);
      if (input.mode === "string") return mod.stringValue(input.value);
      return mod.readTomlLines(input.text) ?? undefined;
    }
    case "terraform": {
      const mod = await load("detectors/terraform/parse-version-files");
      return input.mode === "file" ? mod.parseTerraformVersionFile(input.text) : mod.parseToolVersionsTerraform(input.text);
    }
    case "toolVersions.parse": {
      const { parseToolVersionEntries } = await load("version-files/tool-versions");
      return parseToolVersionEntries(input.text, input.options ?? {});
    }
    case "npmManifest": {
      const mod = await load("detectors/npm/manifest");
      if (input.mode === "declared") return Object.fromEntries(mod.declaredDependencies(input.manifest));
      if (input.mode === "line") return mod.declarationLine(input.text, input.section, input.name);
      if (input.mode === "offset") return mod.declarationOffset(input.text, input.section, input.name);
      return mod.parsePackageManifest(input.text);
    }
    case "sdk": {
      const mod = await load("sdk");
      const value = input.mode === "rule" ? input.value : reviveFunctions(input.value);
      if (input.mode === "rule") return mod.isDeprecationRule(value);
      if (input.mode === "assert") return mod.assertDetectorCompatible(value);
      const defined = mod.defineDetector(value);
      if (input.mode === "define") {
        return {
          apiVersion: defined.apiVersion,
          id: defined.id,
          scan: typeof defined.scan,
        };
      }
      return defined;
    }
    case "cachePaths": {
      const mod = await load("cache-paths");
      let result;
      if (input.mode === "cache") result = mod.defaultCacheDirectory(input.env ?? {}, input.platform, input.home);
      else if (input.mode === "scan") result = mod.defaultScanCacheDirectory(input.env ?? {});
      else if (input.mode === "scanFile") result = mod.scanManifestFile(input.directory, input.root);
      else result = mod.detectorManifestFile(input.directory, input.root, input.detectorId);
      return pathText(result);
    }
    case "dataText": {
      const mod = await load("data-text");
      if (input.mode === "stale") return mod.staleDataWarning(input.info);
      if (input.mode === "status") return mod.renderDataStatusText(input.status);
      return mod.renderDataUpdateText(input.result);
    }
    case "baseline": {
      const mod = await load("baseline");
      if (input.mode === "issues") return mod.suppressionIssues(input.entry);
      if (input.mode === "days") return mod.daysBetween(input.from, input.to);
      if (input.mode === "merge") return mod.mergeBaselines(input.baselines);
      if (input.mode === "append") return mod.appendHistory(input.history, input.entry);
      if (input.mode === "trend") return mod.debtTrendLine(input.history);
      if (input.mode === "fingerprint") return mod.findingFingerprint(input.finding);
      if (input.mode === "expiredFail") return mod.expiredSuppressionsFail(input.policy, input.expired);
      return mod.expiringSuppressions(input.matched, input.today, input.warnWithinDays);
    }
    case "planTouch": {
      const { touchSet } = await load("plan-touch-set");
      return touchSet(input.finding, input.context);
    }
    case "ruleResources": {
      const mod = await load("rule-resources");
      if (input.mode === "uri") return mod.ruleUri(input.id);
      return mod.toRuleDocument(input.rule);
    }
    case "forecastTimeline": {
      const mod = await load("forecast-timeline");
      if (input.mode === "buckets") return mod.forecastBuckets(input.forecast, input.predictions ?? []);
      if (input.mode === "prediction") return mod.predictionText(input.prediction);
      return mod.renderForecastTimeline(input.forecast, input.options ?? {});
    }
    case "forecastCore": {
      const mod = await load("forecast-core");
      if (input.mode === "weather") return mod.forecastWeather(input.events, input.hasNoData);
      if (input.mode === "singleLine") return mod.singleLine(input.text);
      if (input.mode === "location") return mod.locationText(input.location);
      return mod.renderForecastText(input.forecast);
    }
    case "mermaid": {
      const mod = await load("mermaid");
      if (input.mode === "escape") return mod.escapeMermaid(input.value);
      if (input.mode === "label") return mod.escapeMermaidLabel(input.value);
      if (input.mode === "scan") return mod.renderScanMermaid(input.result, input.asOf);
      return mod.renderForecastMermaid(input.forecast);
    }
    case "sarif.render": {
      const { renderSarif } = await load("reporters/sarif");
      return renderSarif(input.result, input.options);
    }
    case "verdict.overlaps": {
      const { ruleOverlaps } = await load("verdict");
      return ruleOverlaps(input.rule, input.range);
    }
    case "versionCeiling": {
      const mod = await load("version-ceiling");
      if (input.mode === "compare") return mod.compareVersions(input.left, input.right);
      if (input.mode === "ceiling") return mod.ceilingRule(input.rules, input.constraint, input.segment, input.step) ?? undefined;
      return mod.containingRule(input.rules, input.exact) ?? undefined;
    }
    case "resolve": {
      const mod = await load("engine/resolve");
      if (input.mode === "matches") return mod.scanSelectorMatches(input.value, input.detector, input.ruleId);
      if (input.mode === "selection") return mod.applyScanSelection(input.result, input.selection);
      if (input.mode === "sortReferences") return mod.sortReferences(input.references);
      if (input.mode === "advisories") return mod.withAdvisories(input.findings, new Map(input.advisories));
      return mod.sortFindings(input.findings);
    }
    case "usageLog": {
      const mod = await load("usage-log");
      if (input.mode === "path") return mod.usageLogPath(input.env ?? {});
      return mod.renderUsageText(input.summary);
    }
    case "packageFiles": {
      const { parseBoundedJson } = await load("package-files");
      return parseBoundedJson(input.text) ?? undefined;
    }
    case "sourceFiles.language": {
      const { languageFor } = await load("source-files");
      return languageFor(input.path) ?? undefined;
    }
    case "workspaces": {
      const mod = await load("workspaces");
      if (input.mode === "glob") return mod.globToRegExp(input.pattern).test(input.actual);
      if (input.mode === "npmPatterns") {
        return mod.npmWorkspacePatterns(input.manifest, input.pnpm, input.lerna);
      }
      return mod.globToRegExp(input.pattern).source;
    }
    case "githubActions": {
      const mod = await load("detectors/github-actions-runners");
      if (input.mode === "runners") return mod.runnerLabels(input.text, new Set(input.declared ?? []));
      if (input.mode === "matrixNote") {
        return (await load("detectors/github-actions-matrix")).matrixNote(input.combinations);
      }
      if (input.mode === "classify") {
        return (await load("detectors/github-actions-dotnet")).classifyDotnetVersion(input.value);
      }
      if (input.mode === "dotnet") {
        return (await load("detectors/github-actions-dotnet")).setupDotnetVersions(input.text);
      }
      const { parseDocument, LineCounter, isMap } = await import("yaml");
      const matrixMod = await load("detectors/github-actions-matrix");
      const lines = new LineCounter();
      const doc = parseDocument(input.text, { lineCounter: lines, prettyErrors: false });
      if (doc.errors.length > 0 || !isMap(doc.contents)) return undefined;
      const jobs = doc.contents.get("jobs", true);
      if (!isMap(jobs)) return undefined;
      const job = jobs.items[0]?.value;
      if (!isMap(job)) return undefined;
      const matrix = matrixMod.expandMatrix(doc, job);
      if (!matrix) return undefined;
      return {
        dynamic: matrix.dynamic,
        combinations: matrix.combinations.map((combination) =>
          Object.fromEntries([...combination].map(([key, node]) => [key, node.toJS(doc)])),
        ),
      };
    }
    case "helm": {
      const mod = await load("detectors/kubernetes/parse-helm");
      if (input.mode === "chart") return mod.parseChart(input.text);
      if (input.mode === "template") return mod.parseTemplate(input.text);
      return mod.visibleTemplateLines(input.text) ?? undefined;
    }
    case "conda.parse": {
      const { parseCondaEnvironment } = await load("version-files/conda");
      return parseCondaEnvironment(input.text);
    }
    case "mise.parse": {
      const { parseMisePins } = await load("version-files/mise");
      return parseMisePins(input.text);
    }
    case "paidSupport": {
      const mod = await load("paid-support");
      const finding = mod.withPaidSupport(input.finding, input.support);
      return mod.applyPaidSupport([finding], input.declarations, input.today);
    }
    case "forecastVersion": {
      const mod = await load("forecast-version");
      const finding = mod.withForecastVersion(input.finding, input.version);
      const cached = mod.cacheFindingVersion(finding, finding);
      const isPublic = input.public === true;
      const result = isPublic ? mod.publicFinding(cached) : cached;
      return { result, version: mod.forecastVersion(isPublic ? result : finding) ?? undefined };
    }
    case "ruleFinding": {
      const mod = await load("rule-finding");
      if (input.mode === "sort") {
        const findings = input.findings.map((finding) => ({
          id: finding.id,
          ruleId: finding.ruleId ?? "rule",
          title: "Title",
          summary: "Summary",
          severity: "high",
          location: finding.location,
          sources: [],
        }));
        mod.sortFindings(findings);
        return findings.map((finding) => finding.id);
      }
      return mod.ruleFinding(input.rule, input.path, input.line, input.summary);
    }
    case "define": {
      const { defineCodemod } = await load("fix/kit/define");
      const runDefinition = async (entry) => {
        const definition = {
          ...entry.definition,
          plan(result, refuse) {
            if (entry.plan === "filtered") {
              return { root: result.root, findings: result.findings };
            }
            if (entry.plan === "empty") return [];
            throw new Error("unsupported plan fixture");
          },
        };
        const fixer = defineCodemod(definition);
        if (entry.mode === "covers") return fixer.covers?.(entry.finding);
        const refusals = [];
        const result = await fixer.plan(
          { root: entry.root ?? "", findings: entry.findings ?? [] },
          (finding, reason) => refusals.push({ ruleId: finding.ruleId, reason }),
        );
        return { result, refusals };
      };
      if (input.mode === "independent") {
        const results = [];
        for (const entry of input.definitions ?? []) results.push(await runDefinition(entry));
        return results;
      }
      return runDefinition(input);
    }
    case "pythonStdlib": {
      const fs = await import("node:fs/promises");
      const os = await import("node:os");
      const path = await import("node:path");
      const { pythonStdlibAnalyzer } = await load("upgrade/python-stdlib");
      const root = await fs.mkdtemp(path.join(os.tmpdir(), "offing-core-py-"));
      try {
        await fs.writeFile(path.join(root, "app.py"), input.text);
        if (input.mode === "applies") return pythonStdlibAnalyzer.applies(root);
        return await pythonStdlibAnalyzer.analyze(root, { version: input.version });
      } finally {
        await fs.rm(root, { recursive: true, force: true });
      }
    }
    case "lifecycleEvent": {
      const mod = await load("lifecycle-event");
      if (input.mode === "support") return mod.isSupportPhaseMilestone(input.event);
      if (input.mode === "impact") return mod.isComponentImpactRule(input.rule);
      return mod.reportLifecycleEvent(input.event);
    }
    case "treeSitterHelpers": {
      const mod = await load("usage/tree-sitter");
      if (input.mode === "grammar") return mod.grammarFor(input.language, input.path) ?? undefined;
      if (input.mode === "locate") {
        const locate = mod.lineLocator(input.source);
        const point = locate(input.offset);
        return { line: point.line, column: point.column };
      }
      return mod.lineExcerpt(input.lines, input.line);
    }
    case "scanCache": {
      const mod = await load("scan-cache");
      const files = { ...(input.files ?? {}) };
      const fileSystem = {
        async readText(path) {
          if (Object.hasOwn(files, path)) return files[path];
          const error = new Error("ENOENT");
          error.code = "ENOENT";
          throw error;
        },
        async writeTextAtomically(path, content) {
          files[path] = content;
        },
        async remove(path) {
          delete files[path];
        },
      };
      const cache = new mod.ScanCache(input.directory ?? "cache", fileSystem);
      if (input.mode === "get") return (await cache.get(input.entry)) ?? undefined;
      if (input.mode === "get-miss") {
        const other = { ...input.entry, fileHash: "b".repeat(64) };
        return (await cache.get(other)) ?? undefined;
      }
      if (input.mode === "set-get") {
        await cache.set(input.entry);
        return (await cache.get(input.entry)) ?? undefined;
      }
      if (input.mode === "invalidate") {
        await cache.set(input.entry);
        await cache.invalidate(input.entry);
        return (await cache.get(input.entry)) ?? undefined;
      }
      throw new Error("unsupported scan cache fixture");
    }
    case "sourceFiles": {
      const mod = await load("source-files");
      const files = input.files ?? {};
      const children = (dir) => {
        const prefix = dir.endsWith("/") ? dir : `${dir}/`;
        const found = new Map();
        for (const key of Object.keys(files)) {
          if (!key.startsWith(prefix)) continue;
          const rest = key.slice(prefix.length);
          const slash = rest.indexOf("/");
          if (slash < 0) found.set(rest, false);
          else found.set(rest.slice(0, slash), true);
        }
        return [...found].map(([name, isDirectory]) => ({
          name,
          parentPath: dir,
          path: `${dir}/${name}`,
          isDirectory: () => isDirectory,
          isFile: () => !isDirectory,
        }));
      };
      const fileSystem = {
        async readDirectory(dir) {
          return children(dir);
        },
        async size(path) {
          return new TextEncoder().encode(files[path] ?? "").length;
        },
      };
      if (input.mode === "has") return mod.hasSourceFiles(input.root, input.language, fileSystem);
      const wanted = {
        include: (language) => input.include.includes(language),
        stopAtFirst: input.stopAtFirst === true,
      };
      const found = await mod.sourceFiles(input.root, wanted, fileSystem);
      return found.map((file) => ({ path: file.path, language: file.language }));
    }
    case "runtimeSchedule": {
      const { runtimeSchedule } = await load("runtime-lines");
      return runtimeSchedule(input.key, input.asOf);
    }
    default:
      throw new Error(`unknown core adapter op: ${input.op}`);
  }
}
