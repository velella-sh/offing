// Trusted adapter for the v0.1.9 recording of agent memory, answer check, instruction audit,
// session reports, guard parsing, dependency checks and fix hints.
export async function run(input, importOriginal) {
  switch (input.op) {
    case "events.digest": {
      const { digest } = await importOriginal("agent-memory/events.js");
      return digest(...input.parts);
    }
    case "events.isAgentEvent": {
      const { isAgentEvent } = await importOriginal("agent-memory/events.js");
      return isAgentEvent(input.value);
    }
    case "session.aggregate": {
      const { aggregateSession } = await importOriginal("session-report/aggregate.js");
      return aggregateSession(input.session);
    }
    case "session.render": {
      const { renderSessionReport } = await importOriginal("session-report/render.js");
      return renderSessionReport(input.report, input.format);
    }
    case "session.redact": {
      const mod = await importOriginal("session-report/redact.js");
      return input.fn === "sessionLabel" ? mod.sessionLabel(input.value) : mod.publicToken(input.value);
    }
    case "answer.sourceLine": {
      const { answerSourceLine } = await importOriginal("answer-check/contracts.js");
      return answerSourceLine(input.block, input.localLine);
    }
    case "answer.extract": {
      const { extractAnswer } = await importOriginal("answer-check/extract.js");
      return extractAnswer(input.content);
    }
    case "answer.validPath": {
      const { validVirtualPath } = await importOriginal("answer-check/virtual-path.js");
      return validVirtualPath(input.path);
    }
    case "answer.virtualPath": {
      const { virtualPath } = await importOriginal("answer-check/virtual-path.js");
      return virtualPath(input.language, input.label, input.content);
    }
    case "answer.snippetStagePath": {
      const { snippetStagePath } = await importOriginal("answer-check/virtual-path.js");
      const value = snippetStagePath(input.language, input.label, input.content);
      return value === undefined ? undefined : value;
    }
    case "answer.renderMarkdown": {
      const { renderAnswerMarkdown } = await importOriginal("answer-check/report.js");
      return renderAnswerMarkdown(input.report);
    }
    case "answer.scanBlock": {
      const { scanAnswerBlock } = await importOriginal("answer-check/scan.js");
      const scanners = {
        snippet: async ({ path, content }) => {
          const key = `${path}\0${content}`;
          const result = input.snippets?.[key] ?? input.snippets?.[path];
          if (result && result.error) throw new Error(result.error);
          return result ?? { findings: [] };
        },
        dependency: async ({ purl, version }) => {
          const key = version ? `${purl}@${version}` : purl;
          const result = input.dependencies?.[key] ?? input.dependencies?.[purl];
          if (result && result.error) throw new Error(result.error);
          return result ?? { status: "no-data", findings: [] };
        },
      };
      return scanAnswerBlock(input.block, input.limit, scanners);
    }
    case "instruction.classify": {
      const { classifyInstruction } = await importOriginal("instruction-audit/classify.js");
      return classifyInstruction(input.block);
    }
    case "instruction.render": {
      const { renderInstructionAudit } = await importOriginal("instruction-audit/report.js");
      return renderInstructionAudit(input.report, input.json);
    }
    case "guard.parseNpmPackage": {
      const { parseNpmPackage } = await importOriginal("guard-parse.js");
      const value = parseNpmPackage(input.spec);
      return value === undefined ? undefined : value;
    }
    case "guard.parseInstall": {
      const { parseInstall } = await importOriginal("guard-parse.js");
      return parseInstall(input.command, input.args);
    }
    case "guard.parseNpmInstall": {
      const { parseNpmInstall } = await importOriginal("guard.js");
      return parseNpmInstall(input.args);
    }
    case "guard.parseGuardArgs": {
      const { parseGuardArgs } = await importOriginal("guard.js");
      return parseGuardArgs(input.args);
    }
    case "guard.evaluate": {
      const { evaluateGuard } = await importOriginal("guard.js");
      return evaluateGuard(input.checks, input.options);
    }
    case "guard.blocks": {
      const { blocksInstall } = await importOriginal("guard.js");
      return blocksInstall(input.check, input.failOn);
    }
    case "dependency.check": {
      const { createDependencyChecker } = await importOriginal("check-dependency.js");
      return createDependencyChecker(input.rules)(input.request);
    }
    case "fix.packageCommand": {
      const { packageFixCommand } = await importOriginal("fix-hint.js");
      const value = packageFixCommand(input.purl, input.replacement);
      return value === undefined ? undefined : value;
    }
    case "fix.hintLines": {
      const { fixHintLines } = await importOriginal("fix-hint.js");
      return fixHintLines(input.finding);
    }
    case "fix.hint": {
      const { fixHint } = await importOriginal("fix-hint.js");
      return fixHint(input.finding, input.purl, input.runtimes);
    }
    case "cli.guardOptionCount": {
      const { guardOptionCount } = await importOriginal("cli-args.js");
      return guardOptionCount(input.args);
    }
    case "cli.cliOptionArgs": {
      const { cliOptionArgs } = await importOriginal("cli-args.js");
      return cliOptionArgs(input.args);
    }
    case "prompt.parseArguments": {
      const { parsePromptArguments } = await importOriginal("prompt-segment.js");
      return parsePromptArguments(input.args);
    }
    default:
      throw new Error(`unknown agent-context adapter op ${JSON.stringify(input.op)}`);
  }
}
