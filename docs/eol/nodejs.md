---
title: "Is Node.js end of life? — versions, dates, sources"
description: "Some Node.js releases are end of life. Node.js 25 is end-of-life as of 2026-06-01. This page lists 83 reviewed lifecycle rules for pkg:generic/nodejs, with the status, date, and source for each."
permalink: "/eol/nodejs.html"
canonical_url: "https://velella.sh/offing/eol/nodejs.html"
---

# Is Node.js end of life?

**Some Node.js releases are end of life.** Node.js 25 is end-of-life as of 2026-06-01. This page lists 83 reviewed lifecycle rules for `pkg:generic/nodejs`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:generic/nodejs
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Node.js 25 is end-of-life](../rules/nodejs.runtime.eol-25.html) | End of life | 2026-06-01 | `vers:semver/>=25.0.0\|<26.0.0` | [Node.js Release Working Group schedule](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) |
| [Node.js 20 is end-of-life](../rules/nodejs.runtime.eol-20.html) | End of life | 2026-04-30 | `vers:semver/>=20.0.0\|<21.0.0` | [Node.js Release Working Group schedule](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) |
| [Node.js 23 is end-of-life](../rules/nodejs.runtime.eol-23.html) | End of life | 2025-06-01 | `vers:semver/>=23.0.0\|<24.0.0` | [Node.js Release Working Group schedule](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) |
| [Node.js 18 is end-of-life](../rules/nodejs.runtime.eol-18.html) | End of life | 2025-04-30 | `vers:semver/>=18.0.0\|<19.0.0` | [Node.js Release Working Group schedule](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) |
| [Node.js 21 is end-of-life](../rules/nodejs.runtime.eol-21.html) | End of life | 2024-06-01 | `vers:semver/>=21.0.0\|<22.0.0` | [Node.js Release Working Group schedule](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) |
| [Legacy Node.js runtime is end-of-life](../rules/nodejs.runtime.legacy.html) | End of life | 2023-09-11 | `vers:semver/<18.0.0` | [Node.js end-of-life releases](https://nodejs.org/en/about/eol), [Node.js project confirms end of life of Node.js 18 and all older versions](https://nodejs.org/en/blog/announcements/node-18-eol-support), [Node.js release working group schedule](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json), [Node.js 16 end-of-life announcement](https://nodejs.org/en/blog/announcements/nodejs16-eol) |
| [Node.js 19 is end-of-life](../rules/nodejs.runtime.eol-19.html) | End of life | 2023-06-01 | `vers:semver/>=19.0.0\|<20.0.0` | [Node.js Release Working Group schedule](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) |
| [Assert.CallTracker has been removed](../rules/nodejs.symbol.assert.calltracker.html) | Removed | 2025-10-15 | `vers:semver/>=25.0.0` | [Node.js deprecations: DEP0173](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [The hash and mgf1Hash options of RSA-PSS key generation have been removed](../rules/nodejs.symbol.crypto.rsa-pss-options.html) | Removed | 2025-10-15 | `vers:semver/>=25.0.0` | [Node.js deprecations: DEP0154](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Fs.F_OK, fs.R_OK, fs.W_OK and fs.X_OK have been removed](../rules/nodejs.symbol.fs.access-constants.html) | Removed | 2025-10-15 | `vers:semver/>=25.0.0` | [Node.js deprecations: DEP0176](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [The recursive option of fs.rmdir has been removed](../rules/nodejs.symbol.fs.rmdir-recursive.html) | Removed | 2025-10-15 | `vers:semver/>=25.0.0` | [Node.js deprecations: DEP0147 fs.rmdir recursive](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [SlowBuffer has been removed](../rules/nodejs.symbol.slowbuffer.html) | Removed | 2025-10-15 | `vers:semver/>=25.0.0` | [Node.js deprecations: DEP0030](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Net._setSimultaneousAccepts has been removed](../rules/nodejs.symbol.net.setsimultaneousaccepts.html) | Removed | 2025-05-06 | `vers:semver/>=24.0.0` | [Node.js deprecations: DEP0121](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Timers.active has been removed](../rules/nodejs.symbol.timers.active.html) | Removed | 2025-05-06 | `vers:semver/>=24.0.0` | [Node.js deprecations: DEP0126](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Timers.enroll has been removed](../rules/nodejs.symbol.timers.enroll.html) | Removed | 2025-05-06 | `vers:semver/>=24.0.0` | [Node.js deprecations: DEP0095](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Timers.unenroll has been removed](../rules/nodejs.symbol.timers.unenroll.html) | Removed | 2025-05-06 | `vers:semver/>=24.0.0` | [Node.js deprecations: DEP0096](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Timers._unrefActive has been removed](../rules/nodejs.symbol.timers.unrefactive.html) | Removed | 2025-05-06 | `vers:semver/>=24.0.0` | [Node.js deprecations: DEP0127](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [tls.createSecurePair has been removed](../rules/nodejs.symbol.tls.createsecurepair.html) | Removed | 2025-05-06 | `vers:semver/>=24.0.0` | [Node.js deprecations: DEP0064 tls.createSecurePair](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Tls.SecurePair has been removed](../rules/nodejs.symbol.tls.securepair.html) | Removed | 2025-05-06 | `vers:semver/>=24.0.0` | [Node.js deprecations: DEP0043](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Process.assert has been removed](../rules/nodejs.symbol.process.assert.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0100](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isBoolean has been removed](../rules/nodejs.symbol.util.isboolean.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0045](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isBuffer has been removed](../rules/nodejs.symbol.util.isbuffer.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0046](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isDate has been removed](../rules/nodejs.symbol.util.isdate.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0047](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isError has been removed](../rules/nodejs.symbol.util.iserror.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0048](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isFunction has been removed](../rules/nodejs.symbol.util.isfunction.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0049](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isNull has been removed](../rules/nodejs.symbol.util.isnull.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0050](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isNullOrUndefined has been removed](../rules/nodejs.symbol.util.isnullorundefined.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0051](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isNumber has been removed](../rules/nodejs.symbol.util.isnumber.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0052](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isObject has been removed](../rules/nodejs.symbol.util.isobject.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0053](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isPrimitive has been removed](../rules/nodejs.symbol.util.isprimitive.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0054](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isRegExp has been removed](../rules/nodejs.symbol.util.isregexp.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0055](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [util.isString has been removed](../rules/nodejs.symbol.util.isstring.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0045 to DEP0058 util.is* functions](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isSymbol has been removed](../rules/nodejs.symbol.util.issymbol.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0057](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.isUndefined has been removed](../rules/nodejs.symbol.util.isundefined.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0058](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.log has been removed](../rules/nodejs.symbol.util.log.html) | Removed | 2024-10-16 | `vers:semver/>=23.0.0` | [Node.js deprecations: DEP0059](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [crypto.createCipher and createDecipher have been removed](../rules/nodejs.symbol.crypto.createcipher.html) | Removed | 2024-04-24 | `vers:semver/>=22.0.0` | [Node.js deprecations: DEP0106 crypto.createCipher](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Crypto.DEFAULT_ENCODING has been removed](../rules/nodejs.symbol.crypto.default-encoding.html) | Removed | 2023-04-17 | `vers:semver/>=20.0.0` | [Node.js deprecations: DEP0091](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Tls.parseCertString has been removed](../rules/nodejs.symbol.tls.parsecertstring.html) | Removed | 2022-04-18 | `vers:semver/>=18.0.0` | [Node.js deprecations: DEP0076](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Module.createRequireFromPath has been removed](../rules/nodejs.symbol.module.createrequirefrompath.html) | Removed | 2021-04-20 | `vers:semver/>=16.0.0` | [Node.js deprecations: DEP0130](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Os.tmpDir has been removed](../rules/nodejs.symbol.os.tmpdir.html) | Removed | 2020-04-21 | `vers:semver/>=14.0.0` | [Node.js deprecations: DEP0022](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [The customFds option of child_process has been removed](../rules/nodejs.symbol.child-process.customfds.html) | Removed | 2019-04-23 | `vers:semver/>=12.0.0` | [Node.js deprecations: DEP0006](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Os.getNetworkInterfaces has been removed](../rules/nodejs.symbol.os.getnetworkinterfaces.html) | Removed | 2019-04-23 | `vers:semver/>=12.0.0` | [Node.js deprecations: DEP0023](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.debug has been removed](../rules/nodejs.symbol.util.debug.html) | Removed | 2019-04-23 | `vers:semver/>=12.0.0` | [Node.js deprecations: DEP0028](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.error has been removed](../rules/nodejs.symbol.util.error.html) | Removed | 2019-04-23 | `vers:semver/>=12.0.0` | [Node.js deprecations: DEP0029](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.print has been removed](../rules/nodejs.symbol.util.print.html) | Removed | 2019-04-23 | `vers:semver/>=12.0.0` | [Node.js deprecations: DEP0026](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.puts has been removed](../rules/nodejs.symbol.util.puts.html) | Removed | 2019-04-23 | `vers:semver/>=12.0.0` | [Node.js deprecations: DEP0027](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Crypto.createCredentials has been removed](../rules/nodejs.symbol.crypto.createcredentials.html) | Removed | 2018-10-23 | `vers:semver/>=11.0.0` | [Node.js deprecations: DEP0010](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Crypto.Credentials has been removed](../rules/nodejs.symbol.crypto.credentials.html) | Removed | 2018-10-23 | `vers:semver/>=11.0.0` | [Node.js deprecations: DEP0011](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Tls.convertNPNProtocols has been removed](../rules/nodejs.symbol.tls.convertnpnprotocols.html) | Removed | 2018-10-23 | `vers:semver/>=11.0.0` | [Node.js deprecations: DEP0107](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Tls.CryptoStream has been removed](../rules/nodejs.symbol.tls.cryptostream.html) | Removed | 2018-04-24 | `vers:semver/>=10.0.0` | [Node.js deprecations: DEP0042](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Vm.runInDebugContext has been removed](../rules/nodejs.symbol.vm.runindebugcontext.html) | Removed | 2018-04-24 | `vers:semver/>=10.0.0` | [Node.js deprecations: DEP0069](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Async_hooks.currentId has been removed](../rules/nodejs.symbol.async-hooks.currentid.html) | Removed | 2017-10-31 | `vers:semver/>=9.0.0` | [Node.js deprecations: DEP0070](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Async_hooks.triggerId has been removed](../rules/nodejs.symbol.async-hooks.triggerid.html) | Removed | 2017-10-31 | `vers:semver/>=9.0.0` | [Node.js deprecations: DEP0071](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Intl.v8BreakIterator has been removed](../rules/nodejs.symbol.intl.v8breakiterator.html) | Removed | 2017-10-31 | `vers:semver/>=9.0.0` | [Node.js deprecations: DEP0017](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Node.js 27 reaches end-of-life on 2030-04-30](../rules/nodejs.runtime.eol-27.html) | Scheduled end of life | 2030-04-30 | `vers:semver/>=27.0.0\|<28.0.0` | [Node.js Release Working Group schedule](https://github.com/nodejs/Release/blob/main/schedule.json) |
| [Node.js 26 reaches end-of-life on 2029-04-30](../rules/nodejs.runtime.eol-26.html) | Scheduled end of life | 2029-04-30 | `vers:semver/>=26.0.0\|<27.0.0` | [Node.js Release Working Group schedule](https://github.com/nodejs/Release/blob/main/schedule.json) |
| [Node.js 24 reaches end-of-life on 2028-04-30](../rules/nodejs.runtime.eol-24.html) | Scheduled end of life | 2028-04-30 | `vers:semver/>=24.0.0\|<25.0.0` | [Node.js Release Working Group schedule](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json), [Node.js 24.11.0 LTS announcement and support schedule](https://raw.githubusercontent.com/nodejs/nodejs.org/main/apps/site/pages/en/blog/release/v24.11.0.md) |
| [Node.js 22 reaches end-of-life on 2027-04-30](../rules/nodejs.runtime.eol-22.html) | Scheduled end of life | 2027-04-30 | `vers:semver/>=22.0.0\|<23.0.0` | [Node.js Release Working Group schedule](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) |
| [Module.register is deprecated](../rules/nodejs.symbol.module.register.html) | Deprecated | 2026-03-31 | `vers:semver/>=25.9.0` | [Node.js deprecations: DEP0205](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.types.isNativeError is deprecated](../rules/nodejs.symbol.util.types.isnativeerror.html) | Deprecated | 2025-06-09 | `vers:semver/>=24.2.0` | [Node.js deprecations: DEP0197](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Repl.builtinModules is deprecated](../rules/nodejs.symbol.repl.builtinmodules.html) | Deprecated | 2025-05-06 | `vers:semver/>=24.0.0` | [Node.js deprecations: DEP0191](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [The crypto.Hash constructor is deprecated](../rules/nodejs.symbol.crypto.hash.html) | Deprecated | 2024-04-24 | `vers:semver/>=22.0.0` | [Node.js deprecations: DEP0179](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [The crypto.Hmac constructor is deprecated](../rules/nodejs.symbol.crypto.hmac.html) | Deprecated | 2024-04-24 | `vers:semver/>=22.0.0` | [Node.js deprecations: DEP0181](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [The fs.Stats constructor is deprecated](../rules/nodejs.symbol.fs.stats.html) | Deprecated | 2024-04-24 | `vers:semver/>=22.0.0` | [Node.js deprecations: DEP0180](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Util.toUSVString is deprecated](../rules/nodejs.symbol.util.tousvstring.html) | Deprecated | 2023-09-28 | `vers:semver/>=20.8.0` | [Node.js deprecations: DEP0175](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [url.parse is deprecated](../rules/nodejs.symbol.url.parse.html) | Deprecated | 2022-10-17 | `vers:semver/>=18.13.0` | [Node.js deprecations: DEP0169 url.parse](https://nodejs.org/api/deprecations.html), [Node.js 18.13.0 changelog records url.parse() deprecation](https://github.com/nodejs/node/blob/v18.13.0/doc/changelogs/CHANGELOG_V18.md), [Node.js release history](https://nodejs.org/download/release/index.json) |
| [Process._getActiveRequests and process._getActiveHandles are deprecated](../rules/nodejs.symbol.process.getactive.html) | Deprecated | 2022-02-22 | `vers:semver/>=17.6.0` | [Node.js deprecations: DEP0161](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [New crypto.Certificate() is deprecated](../rules/nodejs.symbol.crypto.certificate.html) | Deprecated | 2020-08-27 | `vers:semver/>=14.9.0` | [Node.js deprecations: DEP0146](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Module.parent is deprecated](../rules/nodejs.symbol.module.parent.html) | Deprecated | 2020-07-20 | `vers:semver/>=14.6.0` | [Node.js deprecations: DEP0144](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Repl._builtinLibs is deprecated](../rules/nodejs.symbol.repl.builtinlibs.html) | Deprecated | 2020-05-19 | `vers:semver/>=14.3.0` | [Node.js deprecations: DEP0142](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Process.mainModule is deprecated](../rules/nodejs.symbol.process.mainmodule.html) | Deprecated | 2020-04-21 | `vers:semver/>=14.0.0` | [Node.js deprecations: DEP0138](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Process._tickCallback is deprecated](../rules/nodejs.symbol.process.tickcallback.html) | Deprecated | 2019-10-11 | `vers:semver/>=12.12.0` | [Node.js deprecations: DEP0134](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Crypto.prng, crypto.pseudoRandomBytes and crypto.rng are deprecated](../rules/nodejs.symbol.crypto.prng.html) | Deprecated | 2018-10-23 | `vers:semver/>=11.0.0` | [Node.js deprecations: DEP0115](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [process.binding is deprecated](../rules/nodejs.symbol.process.binding.html) | Deprecated | 2018-08-15 | `vers:semver/>=10.9.0` | [Node.js deprecations: DEP0111 process.binding](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [The produceCachedData option of vm.Script is deprecated](../rules/nodejs.symbol.vm.script.producecacheddata.html) | Deprecated | 2018-07-04 | `vers:semver/>=10.6.0` | [Node.js deprecations: DEP0110](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [The Buffer() constructor is deprecated](../rules/nodejs.symbol.buffer.constructor.html) | Deprecated | 2018-04-24 | `vers:semver/>=10.0.0` | [Node.js deprecations: DEP0005 Buffer() constructor](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Crypto.fips is deprecated](../rules/nodejs.symbol.crypto.fips.html) | Deprecated | 2018-04-24 | `vers:semver/>=10.0.0` | [Node.js deprecations: DEP0093](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Path._makeLong is deprecated](../rules/nodejs.symbol.path.makelong.html) | Deprecated | 2017-10-31 | `vers:semver/>=9.0.0` | [Node.js deprecations: DEP0080](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [util._extend is deprecated](../rules/nodejs.symbol.util.extend.html) | Deprecated | 2016-04-26 | `vers:semver/>=6.0.0` | [Node.js deprecations: DEP0060 util._extend](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [util.isArray is deprecated](../rules/nodejs.symbol.util.isarray.html) | Deprecated | 2015-09-08 | `vers:semver/>=4.0.0` | [Node.js deprecations: DEP0044 util.isArray](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [fs.exists is deprecated](../rules/nodejs.symbol.fs.exists.html) | Deprecated | 2015-01-14 | `vers:semver/>=1.0.0` | [Node.js deprecations: DEP0034 fs.exists](https://nodejs.org/api/deprecations.html), [io.js release index](https://iojs.org/dist/index.json) |
| [Require.extensions is deprecated](../rules/nodejs.symbol.require.extensions.html) | Deprecated | 2013-05-14 | `vers:semver/>=0.10.6` | [Node.js deprecations: DEP0039](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |
| [Fs.lchmod and fs.lchmodSync are deprecated](../rules/nodejs.symbol.fs.lchmod.html) | Deprecated | 2011-08-26 | `vers:semver/>=0.4.7` | [Node.js deprecations: DEP0035](https://nodejs.org/api/deprecations.html), [Node.js release index](https://nodejs.org/download/release/index.json) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/nodejs.html#faq",
  "url": "https://velella.sh/offing/eol/nodejs.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Node.js end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Node.js releases are end of life. Node.js 25 is end-of-life as of 2026-06-01. This page lists 83 reviewed lifecycle rules for pkg:generic/nodejs, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Node.js?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:generic/nodejs."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Node.js dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
