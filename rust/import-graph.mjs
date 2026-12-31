// Run from the repository with its lockfile dependencies installed.
import { baselineSources, runtimeGraph, sourceProgram } from "./source-model.mjs";

const files = baselineSources();
process.stdout.write(JSON.stringify(runtimeGraph(files, sourceProgram(files)), null, 2) + "\n");
