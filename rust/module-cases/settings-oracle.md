# Settings oracle and timezone data

The Settings module recordings (`settings-*.json`) and the timezone fixture in
`crates/offing/src/port/pull_request_limits.rs` were recorded with:

- Node.js `v24.24.0` (npm package `node@24.24.0`)
- ICU `78.3`
- tzdata `2026e` (`process.versions.tz`)

The local toolchain used to build the Rust data file was macOS `zic (tzcode) 2022g`
(`/usr/sbin/zic`). The baseline TypeScript build is the pinned v0.1.9 commit already
described in `rust/README.md`.

## Build and record

```bash
npm install --prefix /tmp/offing-node24 node@24.24.0 --no-save --no-audit --no-fund
/tmp/offing-node24/node_modules/.bin/node -p 'process.version + " icu=" + process.versions.icu + " tz=" + process.versions.tz'
PATH="/tmp/offing-node24/node_modules/.bin:$PATH" node rust/record.mjs build

rm rust/module-cases/settings-{core,misc,mcp,boundary}.json
for kind in core misc mcp boundary; do
  PATH="/tmp/offing-node24/node_modules/.bin:$PATH" node rust/record-module.mjs \
    rust/module-cases/settings.mjs \
    "rust/module-cases/settings-$kind.inputs.json" \
    "rust/module-cases/settings-$kind.json"
done
```

`settings-core.inputs.json` stores the literal `\u0000offing:non-finite` object shape
used to check that ordinary JSON stays an object. `settings-misc.inputs.json` holds
the timezone, JSON pointer, and JSON number cases; `settings-mcp.inputs.json` holds
the UTF-16 clipping and token-budget cases.

## Rust timezone snapshot

`crates/offing/src/port/tzdata.bin.gz` is built from the same IANA tzdata release
(`tzdata2026e.tar.gz`) with zic, not from a host zoneinfo directory:

```bash
mkdir -p /tmp/offing-tzdata && cd /tmp/offing-tzdata
curl -fsSLO https://data.iana.org/time-zones/releases/tzdata2026e.tar.gz
tar -xzf tzdata2026e.tar.gz
mkdir -p out
zic -d out africa antarctica asia australasia europe northamerica southamerica etcetera factory backward

node - <<'NODE'
const fs = require("fs"), path = require("path"), zlib = require("zlib");
const entries = [];
function walk(dir, rel) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const next = rel ? `${rel}/${entry.name}` : entry.name;
    const file = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(file, next);
    else {
      const bytes = fs.readFileSync(file);
      if (bytes.subarray(0, 4).toString() === "TZif" && next !== "Factory" && next !== "posixrules") {
        entries.push([next, bytes]);
      }
    }
  }
}
walk("out", "");
entries.sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
const header = Buffer.alloc(9);
header.write("OFFZ");
header[4] = 1;
header.writeUInt32BE(entries.length, 5);
const chunks = [header];
for (const [name, bytes] of entries) {
  const nameBytes = Buffer.from(name, "utf8");
  const nameLength = Buffer.alloc(2);
  nameLength.writeUInt16BE(nameBytes.length);
  const length = Buffer.alloc(4);
  length.writeUInt32BE(bytes.length);
  chunks.push(nameLength, nameBytes, length, bytes);
}
const raw = Buffer.concat(chunks);
const gzip = zlib.gzipSync(raw, { level: 9 });
fs.writeFileSync(process.env.OUT ?? "tzdata.bin.gz", gzip);
console.log(entries.length, raw.length, gzip.length);
NODE
```

Set `OUT` to the repository target path before running the heredoc, for example
`OUT=/path/to/offing/crates/offing/src/port/tzdata.bin.gz node - <<'NODE' ...`.

The checked-in file has 597 entries, a 357353-byte uncompressed payload, and 76660
gzip bytes. Its SHA-256 hashes are:

- gzip: `17ed05d6ce19cf829577b0aedd303cfdf6ddbd21bf846cd23ba90c4573acc89d`
- uncompressed OFFZ payload: `f7ca7e8ea232e8a27ee9d0ca8d4ff9cf7f07bbe7fc7870818408629cfc3ffcb4`

Rust parses the bundled TZif files and their POSIX footers; no per-zone override
table is used, so canonical names and IANA aliases follow the same Node 24 tzdata.
The Unix System V compatibility names accepted by ICU (`SystemV/*`) are handled
separately with ICU's fixed offsets and legacy US daylight rules, matched against
the Node 24 oracle.
