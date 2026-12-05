import { versContains } from "@velella/ebb/vers";

import { parseGoMod } from "../detectors/go/parse-go-mod.js";
import { parseGoWork } from "../detectors/go/parse-go-work.js";
import { parseRubyVersion } from "../detectors/ruby/parse-ruby-runtime.js";
import { parseRustToolchain } from "../detectors/rust/parse-rust-toolchain.js";
import type { ForecastPrediction } from "../predicted/presentation.js";
import { reference, type Reference } from "./references.js";

export interface BrowserPrediction {
  identity: string;
  lineVers: string;
  datedRanges: string[];
  asOf: string;
  estimate: ForecastPrediction;
}

const runtimeInputs = {
  "go.mod": {
    identity: "pkg:generic/golang",
    parse: (text: string) => parseGoMod(text).filter(({ kind }) => kind !== "require"),
  },
  "go.work": { identity: "pkg:generic/golang", parse: parseGoWork },
  ".ruby-version": { identity: "pkg:generic/ruby", parse: parseRubyVersion },
  "rust-toolchain": { identity: "pkg:generic/rust", parse: parseRustToolchain },
  "rust-toolchain.toml": { identity: "pkg:generic/rust", parse: parseRustToolchain },
};

function runtimeInput(path: string) {
  const name = path.split("/").at(-1);
  return Object.entries(runtimeInputs).find(([file]) => file === name)?.[1];
}

export function isPredictionInput(path: string): boolean {
  return runtimeInput(path) !== undefined;
}

export function readPredictionInputs(text: string, path: string): Reference[] | undefined {
  const input = runtimeInput(path);
  return input?.parse(text).map(({ value, line }) => {
    const version = /^(?:go|ruby-)?(\d+\.\d+)(?:\.(\d+))?(?:$|p\d+$|rc\d+$)/u.exec(value);
    const release = version?.[1];
    const patch = version?.[2];
    return reference(input.identity, release && (patch === undefined ? release : `${release}.${patch}`), path, line);
  });
}

/** Ebb already removed fully superseded lines at build time. Its VERS matcher handles exact versions here. */
export function browserPrediction(
  data: readonly BrowserPrediction[],
  purl: string,
  version: string,
  today: string,
): ForecastPrediction | undefined {
  const match = data.find(({ identity, lineVers }) => identity === purl && versContains(lineVers, version));
  if (!match || match.asOf > today || match.datedRanges.some((range) => versContains(range, version))) return;
  return match.estimate;
}
