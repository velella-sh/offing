import { ceilingRule, containingRule } from "../version-ceiling.js";
import { declarationDetector } from "./declaration-detector.js";
import {
  parseCabal,
  parseCpanfile,
  parseJuliaManifest,
  parseJuliaProject,
  parseRockspec,
  parseStackYaml,
} from "./more-languages/parse.js";

/**
 * Lua, Perl, Haskell, and Julia lifecycle detector: the `lua` dependency of a `*.rockspec`, the `perl` requirement
 * of a `cpanfile`, the GHC version in `stack.yaml` and `*.cabal` `tested-with`, and Julia's `[compat]` and
 * `julia_version`. GHC rules come from `registry/haskell.json`, the rest from `registry/infrastructure.json`. A
 * constraint is reported only when its newest allowed release line is retired. No file is evaluated.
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
  {
    name: "stack.yaml",
    purl: "pkg:generic/ghc",
    registry: "registry/haskell.json",
    parse: parseStackYaml,
    judge: containingRule,
    declares: (value) => `pins GHC ${value}`,
  },
  {
    name: "*.cabal",
    purl: "pkg:generic/ghc",
    registry: "registry/haskell.json",
    parse: parseCabal,
    // Stable GHC lines have even minor numbers.
    judge: (rules, value) => ceilingRule(rules, value, 1, 2),
    declares: (value) => `is tested with GHC ${value}`,
  },
  {
    name: "Project.toml",
    purl: "pkg:github/julialang/julia",
    parse: parseJuliaProject,
    judge: (rules, value) => ceilingRule(rules, value, 1),
    declares: (value) => `allows Julia ${value}`,
  },
  {
    name: "Manifest.toml",
    purl: "pkg:github/julialang/julia",
    parse: parseJuliaManifest,
    judge: containingRule,
    declares: (value) => `was resolved with Julia ${value}`,
  },
]);
