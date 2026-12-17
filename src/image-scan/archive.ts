import type { FileHandle } from "node:fs/promises";
import { posix } from "node:path";
import { entries, type ReadEntry, type TarInput } from "tar";

import { evidenceFile, object } from "./inventory.js";

const MAX_ARCHIVE_BYTES = 8 * 1024 ** 3;
const MAX_METADATA_BYTES = 64 * 1024 ** 2;
const MAX_ENTRIES = 500_000;

function archivePath(value: unknown): string {
  if (typeof value !== "string" || value.length > 1024 || [...value].some(unsafePathCharacter)) {
    throw new Error("Invalid image archive path.");
  }
  if (value.startsWith("/") || value.split("/").includes("..")) throw new Error("Unsafe image archive path.");
  return posix.normalize(value).replace(/\/$/, "");
}

function unsafePathCharacter(character: string): boolean {
  const code = character.charCodeAt(0);
  return character === "\\" || code < 32 || code === 127;
}

function regular(entry: ReadEntry): boolean {
  return entry.type === "File" || entry.type === "OldFile" || entry.type === "ContiguousFile";
}

interface Budget {
  entries: number;
  payload: number;
  metadata: number;
}

function budget(): Budget {
  return { entries: 0, payload: 0, metadata: 0 };
}

function readEntries(input: TarInput, limits: Budget) {
  return entries(input, {
    strict: true,
    platform: "posix",
    maxMetaEntrySize: 64 * 1024,
    filter(_path, entry) {
      limits.entries += 1;
      limits.payload += entry.size;
      if (limits.entries > MAX_ENTRIES || limits.payload > MAX_ARCHIVE_BYTES) {
        throw new Error("Image archive exceeds the entry or size limit.");
      }
      return true;
    },
  });
}

async function metadata(entry: ReadEntry, limits: Budget): Promise<string> {
  limits.metadata += entry.size;
  if (entry.size > 16 * 1024 ** 2 || limits.metadata > MAX_METADATA_BYTES) {
    throw new Error("Image metadata exceeds the size limit.");
  }
  return entry.text();
}

async function* chunks(file: FileHandle, length: number): AsyncGenerator<Buffer> {
  for (let offset = 0; offset < length; ) {
    const buffer = Buffer.allocUnsafe(Math.min(length - offset, 128 * 1024));
    const { bytesRead } = await file.read(buffer, 0, buffer.length, offset);
    if (bytesRead === 0) throw new Error("Image archive was truncated while reading.");
    offset += bytesRead;
    yield buffer.subarray(0, bytesRead);
  }
}

interface Manifest {
  config: string;
  layers: string[];
}

function parseManifest(document: unknown): Manifest {
  if (!Array.isArray(document) || document.length !== 1 || !object(document[0])) {
    throw new Error("Expected a docker save archive containing exactly one image and platform.");
  }
  const { Config, Layers } = document[0];
  if (!Array.isArray(Layers) || Layers.length > 128) throw new Error("Invalid image layer list.");
  const config = archivePath(Config);
  const layers = Layers.map(archivePath);
  if (new Set(["manifest.json", config, ...layers]).size !== layers.length + 2) {
    throw new Error("Duplicate image archive member in manifest.");
  }
  return { config, layers };
}

async function readManifest(file: FileHandle, length: number): Promise<Manifest> {
  const limits = budget();
  for await (const entry of readEntries(chunks(file, length), limits)) {
    if (archivePath(entry.path) === "manifest.json" && regular(entry)) {
      return parseManifest(JSON.parse(await metadata(entry, limits)));
    }
  }
  throw new Error("Missing manifest.json; use docker image save to create the archive.");
}

interface Layer {
  files: Map<string, string>;
  opaque: Set<string>;
  removed: Set<string>;
  nonDirectories: Set<string>;
  evidenceDirectories: Set<string>;
}

const RUNTIME_BINARIES = /^(?:usr\/(?:local\/)?bin\/(?:node|python\d+(?:\.\d+)?)|usr\/local\/go\/bin\/go)$/;

function whiteout(layer: Layer, path: string, name: string): void {
  const parent = posix.dirname(path);
  if (name === ".wh..wh..opq") layer.opaque.add(parent);
  else layer.removed.add(posix.join(parent, name.slice(4)));
}

async function readLayer(input: TarInput, limits: Budget): Promise<Layer> {
  const layer: Layer = {
    files: new Map(),
    opaque: new Set(),
    removed: new Set(),
    nonDirectories: new Set(),
    evidenceDirectories: new Set(),
  };
  for await (const entry of readEntries(input, limits)) {
    const path = archivePath(entry.path);
    const name = posix.basename(path);
    if (name.startsWith(".wh.")) {
      whiteout(layer, path, name);
      continue;
    }
    layer.files.delete(path);
    const metadataFile = evidenceFile(path);
    const binary = RUNTIME_BINARIES.test(path);
    if (entry.type === "Directory") {
      layer.nonDirectories.delete(path);
      if (metadataFile || binary) layer.evidenceDirectories.add(path);
      continue;
    }
    layer.evidenceDirectories.delete(path);
    layer.nonDirectories.add(path);
    if (!regular(entry)) continue;
    if (metadataFile) layer.files.set(path, await metadata(entry, limits));
    else if (binary) layer.files.set(path, "");
  }
  return layer;
}

function hidden(layer: Layer, path: string): boolean {
  if (layer.removed.has(path) || layer.nonDirectories.has(path) || layer.evidenceDirectories.has(path)) return true;
  for (let parent = posix.dirname(path); ; parent = posix.dirname(parent)) {
    if (layer.opaque.has(parent) || layer.removed.has(parent) || layer.nonDirectories.has(parent)) return true;
    if (parent === ".") return false;
  }
}

function overlay(layers: readonly string[], read: Map<string, Layer>): Map<string, string> {
  const files = new Map<string, string>();
  for (const path of layers) {
    const layer = read.get(path);
    if (!layer) throw new Error(`Missing image layer ${path}.`);
    for (const existing of files.keys()) if (hidden(layer, existing)) files.delete(existing);
    for (const [name, content] of layer.files) files.set(name, content);
  }
  return files;
}

export async function readArchive(
  file: FileHandle,
): Promise<{ config: Record<string, unknown>; files: Map<string, string> }> {
  const stat = await file.stat();
  if (!stat.isFile() || stat.size > MAX_ARCHIVE_BYTES) throw new Error("Expected a regular image archive up to 8 GiB.");
  const manifest = await readManifest(file, stat.size);
  const limits = budget();
  const layerLimits = budget();
  const wanted = new Set(manifest.layers);
  const layers = new Map<string, Layer>();
  let config: Record<string, unknown> | undefined;
  let manifestSeen = false;
  for await (const entry of readEntries(chunks(file, stat.size), limits)) {
    const path = archivePath(entry.path);
    if (!regular(entry)) continue;
    if (path === "manifest.json") {
      if (manifestSeen) throw new Error("Duplicate image manifest.");
      manifestSeen = true;
    } else if (path === manifest.config) {
      const value: unknown = JSON.parse(await metadata(entry, limits));
      if (config || !object(value) || value.os !== "linux") throw new Error("Expected one Linux image configuration.");
      config = value;
    } else if (wanted.has(path)) {
      if (layers.has(path)) throw new Error(`Duplicate image layer ${path}.`);
      layers.set(path, await readLayer(entry.body, layerLimits));
    }
  }
  if (!config || !manifestSeen) throw new Error("Missing image configuration or manifest.");
  return { config, files: overlay(manifest.layers, layers) };
}
