/**
 * The installed-package databases of a root filesystem: dpkg `status`, the apk `installed` file and
 * `rpmdb.sqlite`. Image content is untrusted: files are size-limited, parsed, and never executed.
 */
import { parseRpmDatabase } from "./rpmdb.js";

export interface InstalledPackage {
  name: string;
  version: string;
  /** The database file, as a finding reports it. */
  path: string;
  /** One-based line of the version; absent for the binary RPM database. */
  line?: number;
  arch?: string;
  /** RHEL Application Stream of a modular RPM package. */
  stream?: string;
}

export interface RootfsPackageDatabase {
  installed: InstalledPackage[];
  /** Databases that are present but could not be read, so their packages are unknown. */
  unread: string[];
}

export interface PackageSource {
  path(entry: string): string;
  bytes(entry: string): Promise<Buffer | undefined>;
  list(directory: string): Promise<string[] | undefined>;
}

/** Archive members that are kept up to the database limit instead of the small text limit. */
export const PACKAGE_DATABASES =
  /(?:^|\/)(?:var\/lib\/dpkg\/status(?:\.d\/[^/]+)?|lib\/apk\/db\/installed|(?:var\/lib|usr\/lib\/sysimage)\/rpm\/(?:rpmdb\.sqlite|Packages(?:\.db)?))$/;

const MAXIMUM_PACKAGES = 20_000;

type Parsed = Omit<InstalledPackage, "path">;

/** `dpkg` and `apk` both write one `Key: value` block per package, separated by blank lines. */
function parseBlocks(text: string, nameKey: string, versionKey: string, archKey: string): Parsed[] {
  const found: Parsed[] = [];
  let name: string | undefined;
  let version: { value: string; line: number } | undefined;
  let removed = false;
  let arch: string | undefined;
  const lines = text.split(/\r?\n/);
  for (let index = 0; index <= lines.length && found.length < MAXIMUM_PACKAGES; index += 1) {
    const line = lines[index] ?? "";
    if (line === "") {
      if (name && version && !removed) {
        found.push({ name, version: version.value, line: version.line, ...(arch ? { arch } : {}) });
      }
      [name, version, removed, arch] = [undefined, undefined, false, undefined];
    } else if (line.startsWith(nameKey)) name = line.slice(nameKey.length).trim();
    else if (line.startsWith(versionKey)) version = { value: line.slice(versionKey.length).trim(), line: index + 1 };
    else if (line.startsWith(archKey)) arch = line.slice(archKey.length).trim();
    else if (line.startsWith("Status:")) removed = !/\sinstalled\s*$/.test(line);
  }
  return found;
}

const dpkg = (data: Buffer): Parsed[] => parseBlocks(data.toString("utf8"), "Package:", "Version:", "Architecture:");
const apk = (data: Buffer): Parsed[] => parseBlocks(data.toString("utf8"), "P:", "V:", "A:");

const DATABASES: ReadonlyArray<readonly [string, (data: Buffer) => Parsed[]]> = [
  ["var/lib/dpkg/status", dpkg],
  ["lib/apk/db/installed", apk],
  ["usr/lib/apk/db/installed", apk],
  ["var/lib/rpm/rpmdb.sqlite", parseRpmDatabase],
  ["usr/lib/sysimage/rpm/rpmdb.sqlite", parseRpmDatabase],
  // Berkeley DB (RHEL 8) and ndb databases are reported as unread rather than guessed at.
  ["var/lib/rpm/Packages", () => []],
  ["var/lib/rpm/Packages.db", () => []],
];

export async function readPackageDatabase(source: PackageSource): Promise<{ packages?: RootfsPackageDatabase }> {
  const databases = [...DATABASES];
  for (const name of (await source.list("var/lib/dpkg/status.d")) ?? []) {
    if (!name.endsWith(".md5sums")) databases.push([`var/lib/dpkg/status.d/${name}`, dpkg]);
  }
  const listed = new Map<string, readonly string[]>();
  const result: RootfsPackageDatabase = { installed: [], unread: [] };
  const seen = new Set<string>();
  for (const [entry, parse] of databases) {
    const slash = entry.lastIndexOf("/");
    const directory = entry.slice(0, slash);
    if (!listed.has(directory)) listed.set(directory, (await source.list(directory)) ?? []);
    if (!listed.get(directory)?.includes(entry.slice(slash + 1))) continue;
    const data = await source.bytes(entry);
    const parsed = data ? parse(data) : [];
    if (parsed.length === 0 && data?.length !== 0) result.unread.push(source.path(entry));
    for (const item of parsed) {
      const key = `${item.name}\0${item.version}`;
      if (seen.has(key)) continue;
      seen.add(key);
      result.installed.push({ ...item, path: source.path(entry) });
    }
  }
  return result.installed.length > 0 || result.unread.length > 0 ? { packages: result } : {};
}
