---
title: "url.parse is deprecated — dates, impact, migration"
description: "Node.js first documented the url.parse() deprecation (DEP0169) in v19.0.0 on October 17, 2022 and backported it to v18.13.0 on January 5, 2023."
layout: doc
permalink: "/rules/nodejs.symbol.url.parse.html"
canonical_url: "https://velella.sh/offing/rules/nodejs.symbol.url.parse.html"
image: "/assets/og/nodejs.symbol.url.parse.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/nodejs.symbol.url.parse.json"
---

# url.parse is deprecated

**Deprecated** as of 2022-10-17. Replacement: The WHATWG URL API, new URL(). Source: [Node.js deprecations: DEP0169 url.parse](https://nodejs.org/api/deprecations.html).

Check a version:

```bash
offing check pkg:github/nodejs/node
```

Node.js first documented the url.parse() deprecation (DEP0169) in v19.0.0 on October 17, 2022 and backported it to v18.13.0 on January 5, 2023. Node.js v24.0.0 added a runtime warning for application code. The function is not standardized and can parse URLs inconsistently.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `nodejs` |
| Component | `pkg:github/nodejs/node` |
| Affected versions | `vers:semver/>=18.13.0` |
| Date from the source | 2022-10-17 |
| Replacement | The WHATWG URL API, new URL() |
| Evidence last seen | 2026-10-21 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `nodejs.symbol.url.parse` |

## Sources

- [Node.js deprecations: DEP0169 url.parse](https://nodejs.org/api/deprecations.html) (accessed 2026-12-06)
- [Node.js 18.13.0 changelog records url.parse() deprecation](https://github.com/nodejs/node/blob/v18.13.0/doc/changelogs/CHANGELOG_V18.md) (accessed 2026-12-05)
- [Node.js release history](https://nodejs.org/download/release/index.json) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep the behavior of the call unchanged; check the replacement's argument and error handling differences.

**Steps**

1. **Replace url.parse.** Parse with new URL(input, base) and read its properties instead of the legacy url object; review inputs that are not absolute URLs.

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

This page is generated from [`registry/nodejs.json`](https://github.com/velella-sh/offing/blob/main/registry/nodejs.json), rule `nodejs.symbol.url.parse`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/nodejs.symbol.url.parse.html",
      "url": "https://velella.sh/offing/rules/nodejs.symbol.url.parse.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/nodejs.symbol.url.parse.html",
      "headline": "url.parse is deprecated — dates, impact, migration",
      "description": "Node.js first documented the url.parse() deprecation (DEP0169) in v19.0.0 on October 17, 2022 and backported it to v18.13.0 on January 5, 2023.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "nodejs",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "url.parse is deprecated",
        "identifier": "pkg:github/nodejs/node"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node.js deprecations: DEP0169 url.parse",
          "url": "https://nodejs.org/api/deprecations.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Node.js 18.13.0 changelog records url.parse() deprecation",
          "url": "https://github.com/nodejs/node/blob/v18.13.0/doc/changelogs/CHANGELOG_V18.md"
        },
        {
          "@type": "CreativeWork",
          "name": "Node.js release history",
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
      "@id": "https://velella.sh/offing/rules/nodejs.symbol.url.parse.html#faq",
      "url": "https://velella.sh/offing/rules/nodejs.symbol.url.parse.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/nodejs/node?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2022-10-17. Affected versions: vers:semver/>=18.13.0. Source: Node.js deprecations: DEP0169 url.parse (https://nodejs.org/api/deprecations.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/nodejs/node?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "The WHATWG URL API, new URL()"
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
