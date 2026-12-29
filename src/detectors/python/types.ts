import type { RegistryV2Rule } from "@velella/ebb/registry";
import type { DeprecationRule } from "../../domain.js";

export interface PythonRuntimeRule extends DeprecationRule {
  kind: "runtime";
  maximumVersion: string;
  /** A line with an announced end that has not happened yet (decision 0010): it names exactly that line, not "and older". */
  scheduled?: boolean;
}

export type PythonPackageRule = RegistryV2Rule & { kind: "package"; package: string };

export type PythonRule = PythonRuntimeRule | PythonPackageRule;

export interface Declaration {
  path: string;
  line: number;
  value: string;
  kind: "compatibility range" | "pinned runtime" | "notebook kernel" | "Trove classifier";
  identity?: string;
  notebook?: NotebookLocation;
}

export interface DirectDependency {
  name: string;
  path: string;
  line: number;
  constraint: string;
  notebook?: NotebookLocation;
}

export type ResolvedVersions = Map<string, Set<string>>;

/** One Python project: the root, or a uv workspace member. */
export interface ProjectScan {
  directory: string;
  declarations: Declaration[];
  dependencies: Map<string, DirectDependency>;
  resolved: ResolvedVersions;
}

export type UnknownRecord = Record<string, unknown>;

/** Where a notebook declares something: a JSON Pointer, and the 1-based cell and line unless it is metadata. */
export interface NotebookLocation {
  jsonPointer: string;
  cell?: number;
  cellLine?: number;
}
