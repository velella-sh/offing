/**
 * Reads package names and versions from an `rpmdb.sqlite` without executing anything: the rows of the
 * `Packages` table are walked directly in the SQLite file format, and each row's RPM header is decoded.
 * The file is untrusted: every offset is bounded, and a malformed page or header yields nothing.
 */

export interface RpmPackage {
  name: string;
  /** `version-release`, the form Ebb's rules use. */
  version: string;
  arch?: string;
  /** The Application Stream, from the modularity label `name:stream:version:context`. */
  stream?: string;
}

const MAXIMUM_PAGES = 65_536;
const MAXIMUM_PAYLOAD = 16 * 1024 * 1024;
const TAG_NAME = 1000;
const TAG_VERSION = 1001;
const TAG_RELEASE = 1002;
const TAG_ARCH = 1022;
const TAG_MODULARITY_LABEL = 5096;
const WANTED = new Set([TAG_NAME, TAG_VERSION, TAG_RELEASE, TAG_ARCH, TAG_MODULARITY_LABEL]);

function varint(page: Buffer, at: number): [value: number, next: number] {
  let value = 0;
  for (let index = 0; index < 9; index += 1) {
    const byte = page.readUInt8(at + index);
    value = value * (index === 8 ? 256 : 128) + (index === 8 ? byte : byte & 0x7f);
    if (index === 8 || byte < 0x80) return [value, at + index + 1];
  }
  return [value, at + 9];
}

interface Database {
  readonly data: Buffer;
  readonly pageSize: number;
  readonly usable: number;
}

function page(database: Database, number: number): Buffer {
  return database.data.subarray((number - 1) * database.pageSize, number * database.pageSize);
}

/** The whole record of a table-leaf cell, following its overflow pages. */
function payload(database: Database, leaf: Buffer, at: number): Buffer | undefined {
  const [size, afterSize] = varint(leaf, at);
  const [, start] = varint(leaf, afterSize);
  if (size > MAXIMUM_PAYLOAD) return undefined;
  const { usable } = database;
  const most = usable - 35;
  if (size <= most) return leaf.subarray(start, start + size);
  const least = Math.floor(((usable - 12) * 32) / 255) - 23;
  const spill = least + ((size - least) % (usable - 4));
  const local = spill <= most ? spill : least;
  const chunks = [leaf.subarray(start, start + local)];
  let next = leaf.readUInt32BE(start + local);
  for (let remaining = size - local; remaining > 0 && next !== 0; remaining -= usable - 4) {
    const overflow = page(database, next);
    chunks.push(overflow.subarray(4, 4 + Math.min(remaining, usable - 4)));
    next = overflow.readUInt32BE(0);
  }
  return Buffer.concat(chunks);
}

const SERIAL_SIZES = [0, 1, 2, 3, 4, 6, 8, 8, 0, 0, 0, 0];

/** The columns of a record, each as its raw bytes and serial type. */
function columns(record: Buffer): Array<{ type: number; bytes: Buffer }> {
  const [headerSize, first] = varint(record, 0);
  const result = [];
  let body = headerSize;
  for (let at = first; at < headerSize; ) {
    const [type, next] = varint(record, at);
    at = next;
    const size = type >= 12 ? Math.floor((type - 12) / 2) : (SERIAL_SIZES[type] ?? 0);
    result.push({ type, bytes: record.subarray(body, body + size) });
    body += size;
  }
  return result;
}

/** Every record of the table b-tree at `root`; a page is visited once. */
function rows(database: Database, root: number): Buffer[] {
  const records: Buffer[] = [];
  const pending = [root];
  const seen = new Set<number>();
  while (pending.length > 0 && seen.size < MAXIMUM_PAGES) {
    const number = pending.pop();
    if (number === undefined || seen.has(number)) continue;
    seen.add(number);
    const current = page(database, number);
    const header = number === 1 ? 100 : 0;
    const kind = current[header];
    if (kind !== 5 && kind !== 13) continue;
    const cells = current.readUInt16BE(header + 3);
    const pointers = header + (kind === 5 ? 12 : 8);
    for (let index = 0; index < cells; index += 1) {
      const at = current.readUInt16BE(pointers + index * 2);
      if (kind === 5) pending.push(current.readUInt32BE(at));
      else {
        const record = payload(database, current, at);
        if (record) records.push(record);
      }
    }
    if (kind === 5) pending.push(current.readUInt32BE(header + 8));
  }
  return records;
}

function headerPackage(blob: Buffer): RpmPackage | undefined {
  const count = blob.readUInt32BE(0);
  const store = 8 + count * 16;
  if (store > blob.length) return undefined;
  const values = new Map<number, string>();
  for (let entry = 8; entry < store; entry += 16) {
    const tag = blob.readUInt32BE(entry);
    if (!WANTED.has(tag)) continue;
    const start = store + blob.readUInt32BE(entry + 8);
    const end = blob.indexOf(0, start);
    if (start < blob.length && end >= 0) values.set(tag, blob.toString("utf8", start, end));
  }
  const name = values.get(TAG_NAME);
  const version = values.get(TAG_VERSION);
  const release = values.get(TAG_RELEASE);
  if (!name || !version || !release) return undefined;
  const arch = values.get(TAG_ARCH);
  const stream = values.get(TAG_MODULARITY_LABEL)?.split(":")[1];
  return { name, version: `${version}-${release}`, ...(arch ? { arch } : {}), ...(stream ? { stream } : {}) };
}

export function parseRpmDatabase(data: Buffer): RpmPackage[] {
  if (data.length < 100 || data.toString("latin1", 0, 16) !== "SQLite format 3\u0000") return [];
  try {
    const declared = data.readUInt16BE(16);
    const pageSize = declared === 1 ? 65_536 : declared;
    if (pageSize < 512) return [];
    const database = { data, pageSize, usable: pageSize - data.readUInt8(20) };
    const table = rows(database, 1)
      .map(columns)
      .find((row) => row[0]?.bytes.toString() === "table" && row[1]?.bytes.toString() === "Packages");
    const root = table?.[3];
    if (!root || root.bytes.length === 0) return [];
    return rows(database, root.bytes.readUIntBE(0, root.bytes.length)).flatMap((record) => {
      const blob = columns(record).find(({ type }) => type >= 12 && type % 2 === 0);
      const found = blob && headerPackage(blob.bytes);
      return found ? [found] : [];
    });
  } catch {
    return [];
  }
}
