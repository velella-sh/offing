import process from "node:process";

import { renderRuleTestText, RuleTestError, testRule } from "../rule-test.js";
import type { CliCommand } from "./types.js";

/** `rules test` runs one rule against its match and clean fixtures. */
export const command: CliCommand = {
  name: "rules",
  flags: [],
  example: "offing rules test npm.package.request.deprecated",
  usage: [
    "  offing rules test <id>   # run a rule against tests/fixtures/<id>/match and clean; exits 1 on a failed fixture",
  ],
  usageSlots: [58],
  async run(args, ctx) {
    const [subcommand, ...rest] = args;
    if (subcommand === "test") {
      const ruleId = rest[0];
      if (rest.length !== 1 || ruleId === undefined || ruleId.startsWith("-"))
        return ctx.fail("usage", "Usage: offing rules test <rule-id>");
      try {
        const result = await testRule(ruleId);
        process.stdout.write(`${renderRuleTestText(result)}\n`);
        return result.passed ? 0 : ctx.exitCodes.policy;
      } catch (error) {
        if (error instanceof RuleTestError) return ctx.failError(error);
        throw error;
      }
    }
    return ctx.fail("usage", "Usage: offing rules test <rule-id>");
  },
};
