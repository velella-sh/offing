import { ceilingRule } from "../version-ceiling.js";
import { declarationDetector } from "./declaration-detector.js";
import { parseCpanfile, parseRockspec } from "./more-languages/parse.js";

/**
 * Lua and Perl lifecycle detector: the `lua` dependency of a `*.rockspec` and the `perl` requirement of a
 * `cpanfile`, against the rules in `registry/infrastructure.json`. Only a constraint whose newest allowed
 * release line is retired is reported; a minimum version alone is not. Neither file is evaluated.
 */
export const moreLanguagesDetector = declarationDetector("more-languages", [
  {
    name: "*.rockspec",
    purl: "pkg:generic/lua",
    parse: parseRockspec,
    judge: (rules, value) => ceilingRule(rules, value, 1),
    declares: (value) => `requires Lua ${value}`,
  },
  {
    name: "cpanfile",
    purl: "pkg:generic/perl",
    parse: parseCpanfile,
    // Stable Perl lines have even minor numbers.
    judge: (rules, value) => ceilingRule(rules, value, 1, 2),
    declares: (value) => `requires Perl ${value}`,
  },
]);
