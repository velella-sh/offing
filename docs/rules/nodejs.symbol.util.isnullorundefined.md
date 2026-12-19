---
title: "Util.isNullOrUndefined has been removed — dates, impact, migration"
description: "Node.js removed util.isNullOrUndefined (DEP0051: documentation-only since v4.0.0, runtime deprecation since v22.0.0, end-of-life since v23.0.0)."
layout: doc
permalink: "/rules/nodejs.symbol.util.isnullorundefined.html"
canonical_url: "https://velella.sh/offing/rules/nodejs.symbol.util.isnullorundefined.html"
image: "/assets/og/nodejs.symbol.util.isnullorundefined.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/nodejs.symbol.util.isnullorundefined.json"
---

# Util.isNullOrUndefined has been removed

**Removed** as of 2024-10-16. Replacement: arg === null || arg === undefined. Source: [Node.js deprecations: DEP0051](https://nodejs.org/api/deprecations.html).

Check a version:

```bash
offing check pkg:github/nodejs/node
```

Node.js removed util.isNullOrUndefined (DEP0051: documentation-only since v4.0.0, runtime deprecation since v22.0.0, end-of-life since v23.0.0).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `nodejs` |
| Component | `pkg:github/nodejs/node` |
| Affected versions | `vers:semver/>=23.0.0` |
| Date from the source | 2024-10-16 |
| Replacement | arg === null \|\| arg === undefined |
| Evidence last seen | 2026-10-21 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `nodejs.symbol.util.isnullorundefined` |

## Sources

- [Node.js deprecations: DEP0051](https://nodejs.org/api/deprecations.html) (accessed 2026-12-06)
- [Node.js release index](https://nodejs.org/download/release/index.json) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep the behavior of the code unchanged; check the replacement's argument and return-value differences.

**Steps**

1. **Replace the usage.** Replace each reported use of util.isNullOrUndefined with arg === null || arg === undefined.

**Verification**

- `npm run test --if-present`: Run the repository tests when defined.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Assert.CallTracker has been removed](nodejs.symbol.assert.calltracker.html)
- [Async_hooks.currentId has been removed](nodejs.symbol.async-hooks.currentid.html)
- [Async_hooks.triggerId has been removed](nodejs.symbol.async-hooks.triggerid.html)
- [The Buffer() constructor is deprecated](nodejs.symbol.buffer.constructor.html)
- [The customFds option of child_process has been removed](nodejs.symbol.child-process.customfds.html)
- [New crypto.Certificate() is deprecated](nodejs.symbol.crypto.certificate.html)
- [crypto.createCipher and createDecipher have been removed](nodejs.symbol.crypto.createcipher.html)
- [Crypto.createCredentials has been removed](nodejs.symbol.crypto.createcredentials.html)
- [Crypto.Credentials has been removed](nodejs.symbol.crypto.credentials.html)
- [Crypto.DEFAULT_ENCODING has been removed](nodejs.symbol.crypto.default-encoding.html)
- [Crypto.fips is deprecated](nodejs.symbol.crypto.fips.html)
- [The crypto.Hash constructor is deprecated](nodejs.symbol.crypto.hash.html)

### Same ecosystem

- [Node.js 18 is end-of-life](nodejs.runtime.eol-18.html)
- [Node.js 19 is end-of-life](nodejs.runtime.eol-19.html)
- [Node.js 20 is end-of-life](nodejs.runtime.eol-20.html)
- [Node.js 21 is end-of-life](nodejs.runtime.eol-21.html)
- [Node.js 22 reaches end-of-life on 2027-04-30](nodejs.runtime.eol-22.html)
- [Node.js 23 is end-of-life](nodejs.runtime.eol-23.html)
- [Node.js 24 reaches end-of-life on 2028-04-30](nodejs.runtime.eol-24.html)
- [Node.js 25 is end-of-life](nodejs.runtime.eol-25.html)


## Data

This page is generated from [`registry/nodejs.json`](https://github.com/velella-sh/offing/blob/main/registry/nodejs.json), rule `nodejs.symbol.util.isnullorundefined`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/nodejs.symbol.util.isnullorundefined.html",
      "url": "https://velella.sh/offing/rules/nodejs.symbol.util.isnullorundefined.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/nodejs.symbol.util.isnullorundefined.html",
      "headline": "Util.isNullOrUndefined has been removed — dates, impact, migration",
      "description": "Node.js removed util.isNullOrUndefined (DEP0051: documentation-only since v4.0.0, runtime deprecation since v22.0.0, end-of-life since v23.0.0).",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "nodejs",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Util.isNullOrUndefined has been removed",
        "identifier": "pkg:github/nodejs/node"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node.js deprecations: DEP0051",
          "url": "https://nodejs.org/api/deprecations.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Node.js release index",
          "url": "https://nodejs.org/download/release/index.json"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/nodejs.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/nodejs.symbol.util.isnullorundefined.html#faq",
      "url": "https://velella.sh/offing/rules/nodejs.symbol.util.isnullorundefined.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/nodejs/node?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2024-10-16. Affected versions: vers:semver/>=23.0.0. Source: Node.js deprecations: DEP0051 (https://nodejs.org/api/deprecations.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/nodejs/node?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "arg === null || arg === undefined"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/nodejs/node?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/nodejs/node."
          }
        }
      ]
    }
  ]
}
</script>
