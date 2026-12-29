---
title: "Codemods"
description: "Plan deterministic repairs and verify new codemods with fixtures."
---

# Codemods

The codemod kit checks deterministic repairs against source fixtures. Use `offing fix` to preview built-in
repairs, or use the [codemod v1 specification](spec/codemod/v1.md) to write and test your own codemod.
The planner produces unified diffs and records findings it declines to repair in `offing fix --json`.
See [codemod coverage](CODEMOD_COVERAGE.md) for supported runtime and Kubernetes edits and the pinned measurement. The [package successor audit](internal/REPLACEMENT_AUDIT.md) records gaps in the released Ebb data.

```bash
offing fix --dry-run           # print the patches
offing fix --branch            # apply them on a local branch and re-scan
offing codemod test ./my-codemod
```

## Package successors

The `codemods` fixer can swap a direct package dependency when the active Ebb rule names one reviewed,
compatible successor and supplies an explicit version range in the same ecosystem. It edits standard
dependency sections in `package.json`, individual declarations in `requirements*.txt`, and PEP 621
dependency arrays or plain Poetry dependency entries in `pyproject.toml`. Exact pins stay exact. Range
declarations retain their supported syntax and are refused when the successor range cannot use that style.

A swap is refused when it would leave observed imports broken, when the successor is already declared,
or when the declaration is ambiguous. A package-manager lockfile in the manifest directory or an ancestor
blocks the swap because the fixer cannot resolve the successor's dependency graph offline. The refusal
names the lockfile. Hashed, generated, included, or constrained requirements also need manual review.

Ebb 0.2.1 supplies npm successor ranges for `natives` and two Nuxt 2 tooling packages, which require
application changes before the manifest can be swapped, and supplies no versioned PyPI successors.

| npm package | Reviewed successor |
| --- | --- |
| `@hapi/joi` | `joi` |
| `@humanwhocodes/config-array` | `@eslint/config-array` |
| `@humanwhocodes/object-schema` | `@eslint/object-schema` |
| `babel-eslint` | `@babel/eslint-parser` |
| `boom` | `@hapi/boom` |
| `cryptiles` | `@hapi/cryptiles` |
| `i18next-parser` | `i18next-cli` |
| `jade` | `pug` |
| `koa-router` | `@koa/router` |
| `node-pre-gyp` | `@mapbox/node-pre-gyp` |
| `node-sass` | `sass` |
| `rollup-plugin-babel` | `@rollup/plugin-babel` |
| `rollup-plugin-terser` | `@rollup/plugin-terser` |
| `sntp` | `@hapi/sntp` |
| `sourcemap-codec` | `@jridgewell/sourcemap-codec` |

| PyPI package | Reviewed successor |
| --- | --- |
| `agentops-toolkit` | `agentops-accelerator` |
| `distribute` | `setuptools` |
| `imagej` | `pyimagej` |
| `pep8` | `pycodestyle` |
| `sklearn` | `scikit-learn` |

Offing previews import and manifest rewrites in `offing fix --dry-run`. Try the `boom` rewrite in a disposable directory.

```bash
example=$(mktemp -d)
printf '%s\n' '{"dependencies":{"boom":"^3.2.2"}}' > "$example/package.json"
printf '%s\n' 'const Boom = require("boom");' > "$example/index.cjs"
offing fix "$example" --dry-run --data-version bundled
```

The diff changes the import to `require("@hapi/boom")`. The dry run leaves both files untouched, and
the proposed patch contains only `index.cjs`. Review the successor version and dependency setup before
applying the import patch. A build from this checkout also explains the missing successor range in
`offing fix "$example" --dry-run --json --data-version bundled` under `refusals`.

An unverified replacement is refused when the active Ebb rule omits a successor version range, when the
successor is not in the reviewed compatible set (because it requires manual application changes), when a
lockfile prevents settling the dependency graph offline, or when subpath imports or ambiguous manifest
declarations make an automatic swap unsafe.

When adding a replacement, record the successor and supported range in Ebb with evidence. Review
import compatibility before registering the rule ID in `src/fix/codemods/index.ts` (npm) or
`src/fix/codemods/packages/index.ts` (PyPI), then verify the exact diff and refusal cases with the
`acc-replacements` tests.

### Maven, Gradle, NuGet, Go and RubyGems

`offing fix` also moves a direct dependency to a successor that builds without code changes. Each pair is listed in
`src/fix/codemods/packages/coordinates.ts` and applies only while the Ebb rule names that successor.

| Declared package | Successor | What changes |
| --- | --- | --- |
| `mysql:mysql-connector-java` | `com.mysql:mysql-connector-j` | coordinates in `pom.xml` or a Gradle script |
| `org.slf4j:slf4j-log4j12` | `org.slf4j:slf4j-reload4j` | coordinates |
| `org.hibernate:hibernate-core`, `hibernate-entitymanager`, `hibernate-validator` | the same names under `org.hibernate.orm` or `org.hibernate.validator` | coordinates |
| `StackExchange.Redis.StrongName` | `StackExchange.Redis` | the `PackageReference` id |
| `Polly-Signed` | `Polly` | the `PackageReference` id |
| `github.com/streadway/amqp` v1.0.0 or v1.1.0 | `github.com/rabbitmq/amqp091-go` v1.1.0 | `go.mod`, `go.sum` and import paths |
| `paperclip` | `kt-paperclip` `>= 6.4.2` | the `gem` line in `Gemfile` |

The version stays as declared, except for Go and RubyGems, where the successor is another package. A swap is refused when a
`packages.lock.json`, `gradle.lockfile` or `Gemfile.lock` pins the old package, when a Go module vendors or uses `replace` or
`exclude`, when the successor is already declared, or when the name is not a literal in the manifest. Central NuGet
package versions and Gradle version catalogs are not rewritten. Later `kt-paperclip`
releases state Ruby 2.7 and Rails 5.2 minimums.

## Dockerfile legacy syntax

Rules `container.dockerfile.maintainer` and `container.dockerfile.legacy-env-format` are repaired by the `dockerfile-legacy` fixer.

| Before | After |
| --- | --- |
| `MAINTAINER Offing Team <team@example.com>` | `LABEL org.opencontainers.image.authors="Offing Team <team@example.com>"` |
| `ENV APP_HOME /opt/app` | `ENV APP_HOME="/opt/app"` |

The fixer leaves an instruction alone and reports why when the value contains a double quote or a backslash, when the instruction continues on another line, when the value contains a heredoc, and when the instruction sits inside an `ONBUILD` trigger. An `ENV key=value` assignment is already in the supported form and is not reported.

A worked example lives in [`examples/codemods/dockerfile-legacy`](../examples/codemods/dockerfile-legacy). Its before and after files are committed as `before.image.fixture` and `after.image.fixture` (decision 0027), so a scanner never reads them as a `Dockerfile`. The command below copies the directory to a temporary one, restores the real names there, and prints the patches:

```bash
npm run build
node dist/tools/examples.js codemods/dockerfile-legacy fix
```

`offing fix` repairs some deprecations exactly, at the lines a scan reports, and prints unified diffs that `git apply` accepts. Nothing is written unless you pass `--branch`, and no codemod uses the network or runs the scanned repository's code. A codemod requires an exact source match and records a refusal when it cannot determine the rewrite. Runtime and API upgrades still need compatibility checks in the consuming project.
## node-renames
Rewrites the Node.js deprecations that are pure renames: the old name calls the same implementation. Only the member name changes; the receiver expression and the arguments are kept byte-for-byte.
| Rule | Before | After |
|---|---|---|
| `nodejs.symbol.os.tmpdir` | `os.tmpDir()` | `os.tmpdir()` |
| `nodejs.symbol.path.makelong` | `path._makeLong(p)` | `path.toNamespacedPath(p)` |
| `nodejs.symbol.async-hooks.currentid` | `async_hooks.currentId()` | `async_hooks.executionAsyncId()` |
| `nodejs.symbol.async-hooks.triggerid` | `async_hooks.triggerId()` | `async_hooks.triggerAsyncId()` |
| `nodejs.symbol.crypto.hash` | `crypto.Hash(algorithm)` called without `new` | `crypto.createHash(algorithm)` |
| `nodejs.symbol.crypto.hmac` | `crypto.Hmac(algorithm, key)` called without `new` | `crypto.createHmac(algorithm, key)` |
Each equivalence is read from the Node.js source: [`tmpDir` is `deprecate(tmpdir, …)`](https://github.com/nodejs/node/blob/v13.14.0/lib/os.js#L298), [`_makeLong` is assigned `toNamespacedPath` on both platforms](https://github.com/nodejs/node/blob/v22.23.0/lib/path.js#L1725-L1726), [`currentId` and `triggerId` are renamed to the same functions](https://github.com/nodejs/node/blob/v8.1.4/lib/async_hooks.js#L183-L193), and [`Hash`/`Hmac` called without `new` construct the same object `createHash`/`createHmac` return](https://github.com/nodejs/node/blob/v22.23.0/lib/internal/crypto/hash.js#L88-L163).
Two candidates are not covered because they are not exact aliases. `os.getNetworkInterfaces()` returns the native flat array while `os.networkInterfaces()` builds the keyed object, and `module.createRequire()` validates its argument and decodes non-absolute strings as file URLs while `module.createRequireFromPath()` accepts any path.
Refused, with the reason in `fix --json`:
- a call through a local binding, such as a destructured or aliased import (`const { tmpDir } = require("os"); tmpDir()`);
- an optional call (`os.tmpDir?.()` or `os?.tmpDir()`);
- a computed member access (`os["tmpDir"]()`);
- a constructor call such as `new crypto.Hash(...)`, which is not the call form the rename covers;
`offing fix` prints deterministic patches for findings whose repair is purely syntactic. It never writes a file, never runs a command, and never uses the network; the output is a unified diff that `git apply` accepts.
offing scan .
offing fix . | git apply --check
offing fix . | git apply
A fixer rewrites only the exact form its rule names. A finding it cannot repair without guessing is left in place and reported as a refusal with the reason, so a patch never hides a change the tool did not understand.
## Terraform legacy syntax
Two Terraform language forms have a one-to-one rewrite:
| Finding | Rewrite |
| `terraform.syntax.interpolation-only` | `"${var.name}"` becomes `var.name` |
| `terraform.function.list-map` | `list(a, b)` becomes `tolist([a, b])`; `map(k, v)` becomes `tomap({ k = v })` |
Interpolation-only strings were deprecated in Terraform v0.12.14. Terraform still accepts them, but recommends the bare expression. The `list()` and `map()` functions were removed in Terraform v0.15, so a configuration that still calls them fails to validate on 0.15 and later.
offing scan . --only terraform
offing fix . | git apply
terraform init -backend=false && terraform validate
terraform plan
### What is detected
- A quoted string whose entire value is one `${ ... }` interpolation, in a value, object key, or block label.
- A value call to `list()` or `map()`, including one inside an interpolation expression.
A string with any literal text around the interpolation, such as `"prefix-${var.name}"`, is not interpolation-only and is not reported. Neither are heredocs, comments, plain string contents, `%{ ... }` directives, escaped strings, or the `list(string)` and `map(object({...}))` type constraints, which remain valid.
### What is rewritten
- An interpolation-only string in a value position loses its quotes. A string used as an object key or a block label is refused: removing its quotes would change the key syntax or produce invalid HCL.
- A `list()` or `map()` call is rewritten only when every argument is on one line and the argument count is valid. `list()` needs at least one argument, `map()` needs an even number of key/value arguments, and each key must be an identifier or a quoted string.
- A call whose arguments span lines, an empty `list()`, an odd `map()` argument count, or an expression map key is refused with the reason rather than guessed.
- Files under `.terraform/`, files whose header says another tool generates them, and files without a trailing newline are refused. Finding a file already in its rewritten form leaves nothing for a second pass.
The `examples/codemods/terraform-legacy` directory contains a before and after pair. The detector and codemod use bounded, pure parsing only; Terraform is never run.
## python-imp
Rewrites the `imp` calls that have exact `importlib`, `types`, or `sys` equivalents, so the code runs on Python 3.12, where `imp` was [removed](https://docs.python.org/3/whatsnew/3.12.html#removed).
| Rule | Before | After | Import added |
|---|---|---|---|
| `python.symbol.imp.reload` | `imp.reload(m)` | `importlib.reload(m)` | `import importlib` |
| `python.symbol.imp.new-module` | `imp.new_module(n)` | `types.ModuleType(n)` | `import types` |
| `python.symbol.imp.get-magic` | `imp.get_magic()` | `importlib.util.MAGIC_NUMBER` | `import importlib.util` |
| `python.symbol.imp.get-tag` | `imp.get_tag()` | `sys.implementation.cache_tag` | `import sys` |
| `python.symbol.imp.cache-from-source` | `imp.cache_from_source(p)` | `importlib.util.cache_from_source(p)` | `import importlib.util` |
| `python.symbol.imp.source-from-cache` | `imp.source_from_cache(p)` | `importlib.util.source_from_cache(p)` | `import importlib.util` |
Each equivalence is documented by the standard library: [`importlib.reload`](https://docs.python.org/3/library/importlib.html#importlib.reload), [`types.ModuleType`](https://docs.python.org/3/library/types.html#types.ModuleType), [`importlib.util.MAGIC_NUMBER`](https://docs.python.org/3/library/importlib.html#importlib.util.MAGIC_NUMBER), [`sys.implementation.cache_tag`](https://docs.python.org/3/library/sys.html#sys.implementation), [`importlib.util.cache_from_source`](https://docs.python.org/3/library/importlib.html#importlib.util.cache_from_source), and [`importlib.util.source_from_cache`](https://docs.python.org/3/library/importlib.html#importlib.util.source_from_cache).
Each needed import is added on the line after `import imp` when it is not already present. When every `imp.` use in the file was rewritten, the `import imp` line is replaced by the added imports, because `import imp` itself fails on Python 3.12. When any use remains, `import imp` stays and the new imports are inserted after it.
```python
import imp
module = imp.reload(existing)
magic = imp.get_magic()
becomes
```python
import importlib
import importlib.util
module = importlib.reload(existing)
magic = importlib.util.MAGIC_NUMBER
- `imp.find_module`, `imp.load_module`, `imp.load_source`, and `imp.get_suffixes`, which have no exact equivalent;
- a keyword argument the replacement does not accept, such as `imp.reload(m, file=...)`;
- a second positional argument to `imp.cache_from_source`, where it means `debug_override` in `imp` but `optimization` in `importlib.util`;
- any argument to `imp.get_magic` or `imp.get_tag`, whose replacement is a constant;
- a splat argument, whose names are not visible in the source text;
- a call written through a rebinding, such as `reload = imp.reload; reload(m)`;
- `from imp import ...`, `import imp as ...`, an `import imp` statement that also imports other modules, more than one `import imp`, or one that shares its line with other code;
- a file that cannot be read, has syntax errors, or does not end with a newline.
## node-buffer
Rewrites the deprecated Node.js `Buffer` constructor (`nodejs.symbol.buffer.constructor`, DEP0005) and `SlowBuffer` (`nodejs.symbol.slowbuffer`, DEP0030) when the argument's kind is visible in the source text.
|---|---|
| `new Buffer(<number literal>)` / `Buffer(<number literal>)` | `Buffer.alloc(<number>)` |
| `new Buffer(<string or template literal>[, <string literal encoding>])` | `Buffer.from(<string>[, <encoding>])` |
| `new Buffer(<array literal>)` | `Buffer.from(<array>)` |
| `new SlowBuffer(<number literal>)` | `Buffer.allocUnsafeSlow(<number>)` |
`Buffer.alloc` zero-fills the new buffer. The `Buffer` constructor has zero-filled its numeric form since Node.js 8, so the rewrite keeps the old behavior; Node.js documents the deprecation as [DEP0005](https://nodejs.org/api/deprecations.html#dep0005-buffer-constructor-deprecation).
- an identifier, call, member expression, binary expression, spread, or any other argument whose kind is not a number, string, template without substitutions, or array literal;
- `new Buffer(buffer, offset, length)` and any argument count the table does not list;
- an argument wrapped in a TypeScript type assertion (`as`, `satisfies`, `<T>x`, `!`);
- a template literal with substitutions;
- a `SlowBuffer` call without `new`, or a member-expression form such as `buffer.SlowBuffer(...)`;
- a file that cannot be read, does not end with a newline, or does not parse.
## node-util-is
Rewrites the removed Node.js `util.is*` type checks (DEP0044 to DEP0058) to the native expressions Node.js names for them. Only a call with exactly one argument is rewritten; the argument text is kept byte-for-byte.

| Rule | Before | After |
|---|---|---|
| `nodejs.symbol.util.isarray` | `util.isArray(x)` | `Array.isArray(x)` |
| `nodejs.symbol.util.isboolean` | `util.isBoolean(x)` | `typeof x === "boolean"` |
| `nodejs.symbol.util.isbuffer` | `util.isBuffer(x)` | `Buffer.isBuffer(x)` |
| `nodejs.symbol.util.isdate` | `util.isDate(x)` | `util.types.isDate(x)` |
| `nodejs.symbol.util.isregexp` | `util.isRegExp(x)` | `util.types.isRegExp(x)` |
| `nodejs.symbol.util.isfunction` | `util.isFunction(x)` | `typeof x === "function"` |
| `nodejs.symbol.util.isnull` | `util.isNull(x)` | `x === null` |
| `nodejs.symbol.util.isundefined` | `util.isUndefined(x)` | `x === undefined` |
| `nodejs.symbol.util.isnullorundefined` | `util.isNullOrUndefined(x)` | `x == null` |
| `nodejs.symbol.util.isnumber` | `util.isNumber(x)` | `typeof x === "number"` |
| `nodejs.symbol.util.isstring` | `util.isString(x)` | `typeof x === "string"` |
| `nodejs.symbol.util.issymbol` | `util.isSymbol(x)` | `typeof x === "symbol"` |
| `nodejs.symbol.util.isobject` | `util.isObject(x)` | `x !== null && typeof x === "object"` |
| `nodejs.symbol.util.isprimitive` | `util.isPrimitive(x)` | `x === null \|\| (typeof x !== "object" && typeof x !== "function")` |

Each replacement is the function body Node.js already runs: [`util.js`](https://github.com/nodejs/node/blob/v22.23.0/lib/util.js#L120-L212) implements the checks with those expressions, and the [export table](https://github.com/nodejs/node/blob/v22.23.0/lib/util.js#L634-L689) deprecates each name with the same recommendation. `x == null` is the short form of `x === null || x === undefined` and matches nothing else, because loose equality against `null` never coerces an object. `isDate` and `isRegExp` call `util.types` because the deprecated functions were those checks and `instanceof` fails for values from another realm, which `util.isDate` and `util.isRegExp` accepted.

The call may read `util` through `const util = require("util")`, `require("node:util")`, `import util from "util"`, `import * as util from "node:util"`, or a destructured `const { isArray } = require("util")` / `import { isArray } from "util"`. A destructured call is rewritten in place and its import binding is left alone. When `isDate` or `isRegExp` is called through a destructured binding and no namespace binding exists, the call is refused rather than adding an import.

A replacement that is a binary or logical expression is wrapped in parentheses unless its parent is an expression statement, an `if` or `while` condition, a call argument, a return value, or an initializer, so `!util.isNull(a)` becomes `!(a === null)`.

Refused, with the reason in `fix --json`:
- `util.isError(x)`, which needs `Object.prototype.toString(e) === "[object Error]" || e instanceof Error` and has no exact native equivalent on every supported Node version;
- `util.isObject(x)` or `util.isPrimitive(x)` when `x` is not an identifier or a member chain without calls, because the replacement reads `x` twice;
- a call with no argument, more than one argument, or a spread argument;
- an optional call (`util.isArray?.(x)` or `util?.isArray(x)`);
- a call through a binding the file reassigns, such as `let check = util.isArray; check = other; check(x)`;
- a call that contains another `util.is*` call, whose replacement would overlap;
- a file that cannot be read, does not end with a newline, or does not parse.

The `examples/codemods/node-util-is` directory contains an input file to run `offing fix` against.

## python-utcnow

Rewrites the two `datetime` methods [deprecated in Python 3.12](https://docs.python.org/3/whatsnew/3.12.html#deprecated) — `datetime.utcnow()` (`python.symbol.datetime.utcnow`) and `datetime.utcfromtimestamp(t)` (`python.symbol.datetime.utcfromtimestamp`) — into forms that return the exact same naive value without the deprecated call.

| Import shape | `utcnow()` becomes | `utcfromtimestamp(t)` becomes |
|---|---|---|
| `from datetime import datetime` | `datetime.now(timezone.utc).replace(tzinfo=None)` | `datetime.fromtimestamp(t, timezone.utc).replace(tzinfo=None)` |
| `import datetime` | `datetime.datetime.now(datetime.timezone.utc).replace(tzinfo=None)` | `datetime.datetime.fromtimestamp(t, datetime.timezone.utc).replace(tzinfo=None)` |
| `import datetime as dt` | `dt.datetime.now(dt.timezone.utc).replace(tzinfo=None)` | `dt.datetime.fromtimestamp(t, dt.timezone.utc).replace(tzinfo=None)` |

The naive result is preserved on purpose. The [deprecation note](https://docs.python.org/3/whatsnew/3.12.html#deprecated) and the [`datetime` documentation](https://docs.python.org/3/library/datetime.html#datetime.datetime.utcnow) point to `datetime.now(datetime.UTC)`, whose result is timezone-aware; switching a naive datetime to an aware one changes every comparison, serialization, and arithmetic it takes part in. `.replace(tzinfo=None)` strips the awareness the rewrite itself adds, so the value is byte-for-byte what the deprecated call returned. `timezone.utc` is used instead of `datetime.UTC` because it exists on every supported Python 3, while `datetime.UTC` needs 3.11 or newer.

For the `from datetime import datetime` shape, `timezone` is added to that same import statement when it is not already imported. The rewrite follows the file's import shape per call, so a file that imports the class by name and the module under an alias gets each call rewritten in its own shape.

Refused, with the reason in `fix --json`:

- `from datetime import *`, where the codemod cannot tell where the names come from;
- a call through an alias, such as `from datetime import datetime as d` or a rebinding `utcnow = datetime.utcnow`;
- a file that binds `datetime` both as the module and as the class imported by name, where a call written `datetime.` could read either binding;
- a `timezone` name already bound to something other than `datetime.timezone`, which the rewrite would shadow or read wrongly;
- a `from datetime import datetime` statement that is parenthesized or spans several lines, when `timezone` would have to be added to it;
- a `utcnow` call with arguments, and a `utcfromtimestamp` call with none, with a keyword argument, or with a splat;
- a file that cannot be read, has syntax errors, or does not end with a newline.

The `examples/codemods/python-utcnow` directory contains an input file to run `offing fix` against.

## python-renames

Rewrites the Python 3.12 removals that are one-to-one renames: two symbols with a current replacement, and the deprecated `unittest.TestCase` aliases that call a current assertion. Only the removed name changes; the receiver, arguments, and every other byte are kept.

| Rule | Before | After |
|---|---|---|
| `python.symbol.configparser.safeconfigparser` | `configparser.SafeConfigParser()` | `configparser.ConfigParser()` |
| `python.symbol.io.openwrapper` | `io.OpenWrapper(path)` | `io.open(path)` |
| `python.symbol.unittest.removed-aliases` | `self.assertEquals(a, b)` | `self.assertEqual(a, b)` |
| `python.symbol.unittest.removed-aliases` | `self.assertNotEquals(a, b)` | `self.assertNotEqual(a, b)` |
| `python.symbol.unittest.removed-aliases` | `self.assert_(flag)` | `self.assertTrue(flag)` |
| `python.symbol.unittest.removed-aliases` | `self.failUnless(flag)` | `self.assertTrue(flag)` |
| `python.symbol.unittest.removed-aliases` | `self.failIf(flag)` | `self.assertFalse(flag)` |
| `python.symbol.unittest.removed-aliases` | `self.failUnlessEqual(a, b)` | `self.assertEqual(a, b)` |
| `python.symbol.unittest.removed-aliases` | `self.failIfEqual(a, b)` | `self.assertNotEqual(a, b)` |
| `python.symbol.unittest.removed-aliases` | `self.assertAlmostEquals(a, b)` | `self.assertAlmostEqual(a, b)` |
| `python.symbol.unittest.removed-aliases` | `self.assertNotAlmostEquals(a, b)` | `self.assertNotAlmostEqual(a, b)` |
| `python.symbol.unittest.removed-aliases` | `self.failUnlessAlmostEqual(a, b)` | `self.assertAlmostEqual(a, b)` |
| `python.symbol.unittest.removed-aliases` | `self.failIfAlmostEqual(a, b)` | `self.assertNotAlmostEqual(a, b)` |
| `python.symbol.unittest.removed-aliases` | `self.failUnlessRaises(E, f)` | `self.assertRaises(E, f)` |
| `python.symbol.unittest.removed-aliases` | `self.assertRegexpMatches(s, p)` | `self.assertRegex(s, p)` |
| `python.symbol.unittest.removed-aliases` | `self.assertNotRegexpMatches(s, p)` | `self.assertNotRegex(s, p)` |
| `python.symbol.unittest.removed-aliases` | `self.assertRaisesRegexp(E, p, f)` | `self.assertRaisesRegex(E, p, f)` |

The replacement table is the one in [What's New in Python 3.12](https://docs.python.org/3/whatsnew/3.12.html#removed). `SafeConfigParser` has been an alias of `ConfigParser` since Python 3.2, and `io.OpenWrapper` has been an alias of the built-in `open`. The unittest aliases each called the current assertion directly, so the test result is unchanged.

A `from configparser import SafeConfigParser` or `from io import OpenWrapper` name is renamed in the import statement and at each use, so the binding still exists. A module read through `import configparser as cp` is qualified, so only the member name changes. The unittest aliases use the `method` usage shape: a call on any receiver inside a class that subclasses `unittest.TestCase` or `TestCase` (including an imported alias of it). The receiver is not checked, so `helper.assertEquals(...)` inside a test class is renamed too.

Refused, with the reason in `fix --json`:

- `assertDictContainsSubset(...)`, which Python 3.12 removed without a replacement; rewrite the assertion by hand;
- an alias call that is not inside a `unittest.TestCase` subclass;
- a removed name used through an aliased import, such as `from configparser import SafeConfigParser as Renamed`, where renaming the call alone would leave the binding pointing at the removed name;
- a file that cannot be read, has syntax errors, or does not end with a newline.

The `examples/codemods/python-renames` directory contains an input file to run `offing fix` against.

## kubernetes-ingress-v1

Rewrites a v1beta1 Ingress — `extensions/v1beta1` (`kubernetes.extensions.ingress.v1beta1.removed`) and `networking.k8s.io/v1beta1` (`kubernetes.networking-k8s-io.ingress.v1beta1.removed`) — to `networking.k8s.io/v1`, with the field changes the [Deprecated API Migration Guide](https://kubernetes.io/docs/reference/using-api/deprecation-guide/#ingress-v122) gives for Ingress.

| Before | After |
|---|---|
| `apiVersion: extensions/v1beta1` | `apiVersion: networking.k8s.io/v1` |
| `spec.backend:` | `spec.defaultBackend:` |
| `serviceName: web` and `servicePort: 8080` | `service:` with `name: web` and `port:` with `number: 8080` |
| `serviceName: web` and `servicePort: http` | `service:` with `name: web` and `port:` with `name: http` |
| a path with no `pathType` | `pathType: ImplementationSpecific`, the value the guide gives for a v1beta1 path that matched the implementation's default |

The manifest is edited on the lines the fields are written on and never re-serialized, so the indentation is the file's own, a `# comment` written after a rewritten value moves with that value, and the comments, blank lines, and key order of every untouched field stay where they were. `src/fix/kubernetes.ts` has no Ingress entry and declines these findings, so the two Kubernetes fixers never both rewrite one Ingress, and a `networking.k8s.io/v1` Ingress is not a finding, so a second pass has nothing to do.

Refused, with the reason in `fix --json`:

- a document that contains double curly braces, which mark a Helm template Offing does not render;
- an anchor or an alias anywhere in the Ingress document;
- a backend, `spec`, `rules`, `http`, or `paths` written in flow style, and a document indented with a tab;
- a backend that points at `resource:`, which has no v1 equivalent;
- a backend that is not exactly `serviceName` and `servicePort` on two adjacent lines at the same indent;
- a `servicePort` that is quoted, outside the range of a port number, or neither a port number nor a port name;
- a path with a field other than `path`, `backend`, and `pathType`, or with no backend;
- a manifest that is not valid YAML, does not end with a newline, is larger than Offing reads, or has more documents than Offing rewrites.

The `examples/codemods/k8s-ingress-v1` directory contains a before and after pair.

## GitHub Actions workflow commands

The `workflow-commands` fixer migrates deprecated stdout commands in workflow `run:` steps and composite `action.yml` / `action.yaml` steps:

| Command | Environment file |
| --- | --- |
| `::set-output name=N::V` | `echo "N=V" >> "$GITHUB_OUTPUT"` |
| `::save-state name=N::V` | `echo "N=V" >> "$GITHUB_STATE"` |
| `::set-env name=N::V` | `echo "N=V" >> "$GITHUB_ENV"` |
| `::add-path::P` | `echo "P" >> "$GITHUB_PATH"` |

Only standalone single-line `echo` statements are rewritten. Double quotes, single quotes, and unquoted literal arguments are accepted; single quotes stay single quotes so literal dollar signs keep their meaning. YAML comments and surrounding formatting are preserved.

The effective shell must be exactly `bash` or `sh`. Step `shell:` overrides job `defaults.run.shell`, which overrides workflow defaults. An Ubuntu or macOS hosted runner without a shell setting uses bash; Windows, matrix, and self-hosted runners need an explicit supported shell. PowerShell, cmd, and custom shell templates remain manual.

Refusals explain unsafe values or syntax: `%0A`, `%0D`, `%25` (case-insensitive), literal newlines, embedded quotes or backslashes, command substitution, GitHub expressions, echo options, extra shell commands or redirections, paths that could become echo options, heredocs, continuations, and folded or multiline YAML scalars. Multiline values need environment-file delimiter syntax and must be migrated manually. Simple shell variable expansion in double quotes is preserved; check that the runtime value is a single line before using the patch. No workflow or repository code is executed by detection or patch planning.

See the [before and after example](../examples/codemods/workflow-commands/). The rules cite GitHub's [set-output/save-state deprecation](https://github.blog/changelog/2022-10-11-github-actions-deprecating-save-state-and-set-output-commands/) and [set-env/add-path removal](https://github.blog/changelog/2020-11-09-github-actions-removing-set-env-and-add-path-commands-on-november-16/).

## GitHub Actions SHA pins

The `github-actions-uses` fixer upgrades a SHA-pinned reference to the newest release of the major the rule names, taken from the bundled SHA map, and rewrites the version comment on the same line (adding one if it is missing). The patch warning links the release tag for review. It refuses when the map records no SHA for the current pin or for that major, or when the comment disagrees with the map. See [SHA-pinned actions](GITHUB_ACTION.md#sha-pinned-actions).

## GitHub Actions runner labels

The `github-actions-uses` fixer also rewrites a `runs-on` label to the label its `github-actions.runner.*` rule names, in string, list and group form. When `runs-on` is `${{ matrix.KEY }}`, it rewrites that key's values together with `include` and `exclude`, and drops a value the list already holds. Quotes, comments and layout are kept.

A rule that names no replacement label changes nothing and is reported as a refusal. Offing also refuses YAML aliases, a rewrite that would repeat a matrix combination, a job that names the old label elsewhere (such as in an `if:`), and a label built from part of an expression.

## javax-jakarta

Spring Boot 3 is built on Jakarta EE 9 and later, which [renamed `javax` packages to `jakarta`](https://github.com/spring-projects/spring-boot/wiki/Spring-Boot-3.0-Migration-Guide#jakarta-ee). The `javax-jakarta` fixer runs only when the repository's `pom.xml` or Gradle scripts declare Spring Boot 3 or later and none declares Spring Boot 2, where the same edit would break the build. Raise the Spring Boot version first, then run `offing fix`. The package list follows [OpenRewrite's recipe](https://docs.openrewrite.org/recipes/java/migrate/jakarta/javaxmigrationtojakarta).

| Before | After |
| --- | --- |
| `import javax.persistence.Entity;` | `import jakarta.persistence.Entity;` |
| `@javax.validation.constraints.NotNull` | `@jakarta.validation.constraints.NotNull` |
| `javax.servlet:javax.servlet-api:4.0.1` | `jakarta.servlet:jakarta.servlet-api:6.0.0` |

The coordinates are those of the servlet, persistence, validation, annotation, inject, transaction, JAX-RS, JAXB, WebSocket, and JSON-P APIs. Packages the JDK still owns, such as `javax.sql`, `javax.crypto`, `javax.annotation.processing`, and `javax.transaction.xa`, stay. Java files are read with a parser; in Kotlin only `import` lines are rewritten.

Listed, with the reason in `fix --json`, and left as written:

- another `javax` artifact, such as `javax.servlet:jstl` or `javax.mail:mail`, a version taken from a property, or Gradle map notation;
- `javax.annotation:javax.annotation-api` when a build file uses gRPC or protobuf, whose generated code may import `javax.annotation.Generated`;
- `import javax.annotation.*;`, a string or a resource file that names a `javax` class, and a `javax` name outside an import in Kotlin;
- a repository that builds with both Spring Boot 2 and 3.

Gradle version catalogs and Spring Security or Hibernate API changes are not covered. No registry rule reports `javax` usage, so the patch does not add to the resolved count of a receipt. Build and test the project after applying it.

## php-8

Rewrites what [PHP 8.0 removed](https://www.php.net/manual/en/migration80.incompatible.php) where one spelling means the same on PHP 7.3 and on PHP 8.

| Before | After |
| --- | --- |
| `$text{0}` | `$text[0]` |
| `implode($parts, ",")` | `implode(",", $parts)` |
| `(real) $value`, `is_real($value)` | `(float) $value`, `is_float($value)` |
| `get_magic_quotes_gpc()` | `false` |
| `restore_include_path()` | `ini_restore('include_path')` |
| `FILTER_SANITIZE_MAGIC_QUOTES` | `FILTER_SANITIZE_ADD_SLASHES` |
| `read_exif_data`, `imap_header`, `mbereg*`, `mbsplit` | `exif_read_data`, `imap_headerinfo`, `mb_ereg*`, `mb_split` |

`implode` is reordered only when the second argument is a plain string literal and the first is not. A name the repository declares itself, such as a polyfill, is left alone. Files under `vendor/` and fixture directories are not read, and text outside `<?php ... ?>` is not changed.

Listed and left as written: `create_function`, `each`, `money_format`, `convert_cyr_string`, `ezmlm_hash`, `fgetss`, `gzgetss`, `image2wbmp`, `jpeg2wbmp`, `png2wbmp`, `ldap_sort`, `hebrevc`, `__autoload`, the `(unset)` cast, and a curly brace offset inside a string. Behavior changes that keep the same syntax, such as loose comparison with strings and unparenthesized nested ternaries, are not detected. Run the project's tests on PHP 8 after applying the patch.
