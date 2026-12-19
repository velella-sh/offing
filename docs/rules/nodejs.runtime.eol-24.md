---
title: "Node.js 24 reaches end-of-life on 2028-04-30 — dates, impact, migration"
description: "Node.js 24 is scheduled to stop receiving security and bug fixes on 2028-04-30, according to the Node.js Release Working Group schedule."
layout: doc
permalink: "/rules/nodejs.runtime.eol-24.html"
canonical_url: "https://velella.sh/offing/rules/nodejs.runtime.eol-24.html"
image: "/assets/og/nodejs.runtime.eol-24.svg"
review_date: "2026-12-13"
last_modified_at: "2026-12-13"
json_twin: "/rules/nodejs.runtime.eol-24.json"
---

# Node.js 24 reaches end-of-life on 2028-04-30

**Scheduled end of life** as of 2028-04-30. Replacement: Node.js 26 LTS or later. Source: [Node.js Release Working Group schedule](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json).

Check a version:

```bash
offing check pkg:github/nodejs/node
```

Node.js 24 is scheduled to stop receiving security and bug fixes on 2028-04-30, according to the Node.js Release Working Group schedule.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `nodejs` |
| Component | `pkg:github/nodejs/node` |
| Affected versions | `vers:semver/>=24.0.0\|<25.0.0` |
| Date from the source | 2028-04-30 |
| Replacement | Node.js 26 LTS or later |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-12-13 by ebb-gates@16 |
| Review due | 2027-12-13 (365 days after the last review) |
| Rule ID | `nodejs.runtime.eol-24` |

## Sources

- [Node.js Release Working Group schedule](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) (accessed 2026-12-13)
- [Node.js 24.11.0 LTS announcement and support schedule](https://raw.githubusercontent.com/nodejs/nodejs.org/main/apps/site/pages/en/blog/release/v24.11.0.md) (accessed 2026-12-13)

## Migration

**Constraints**

- Keep package metadata, local version files, CI matrices, and deployment runtimes on a mutually compatible Node.js release.
- Confirm native modules and production dependencies support the target Node.js major.

**Steps**

1. **Update the Node.js declaration.** Raise the reported engines or pinned runtime declaration to Node.js 26 LTS or later.
2. **Align runtime surfaces.** Update matching local version files, CI matrices, container images, and deployment configuration.

**Verification**

- `node --version`: Confirm the active Node.js runtime is supported.
- `npm run test --if-present`: Run the repository test suite on the target runtime when defined.
- `npm run build --if-present`: Verify the project builds on the target runtime.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Node.js 18 is end-of-life](nodejs.runtime.eol-18.html)
- [Node.js 19 is end-of-life](nodejs.runtime.eol-19.html)
- [Node.js 20 is end-of-life](nodejs.runtime.eol-20.html)
- [Node.js 21 is end-of-life](nodejs.runtime.eol-21.html)
- [Node.js 22 reaches end-of-life on 2027-04-30](nodejs.runtime.eol-22.html)
- [Node.js 23 is end-of-life](nodejs.runtime.eol-23.html)
- [Node.js 25 is end-of-life](nodejs.runtime.eol-25.html)
- [Node.js 26 reaches end-of-life on 2029-04-30](nodejs.runtime.eol-26.html)
- [Node.js 27 reaches end-of-life on 2030-04-30](nodejs.runtime.eol-27.html)
- [Legacy Node.js runtime is end-of-life](nodejs.runtime.legacy.html)

### Same ecosystem

- [Assert.CallTracker has been removed](nodejs.symbol.assert.calltracker.html)
- [Async_hooks.currentId has been removed](nodejs.symbol.async-hooks.currentid.html)
- [Async_hooks.triggerId has been removed](nodejs.symbol.async-hooks.triggerid.html)
- [The Buffer() constructor is deprecated](nodejs.symbol.buffer.constructor.html)
- [The customFds option of child_process has been removed](nodejs.symbol.child-process.customfds.html)
- [New crypto.Certificate() is deprecated](nodejs.symbol.crypto.certificate.html)
- [crypto.createCipher and createDecipher have been removed](nodejs.symbol.crypto.createcipher.html)
- [Crypto.createCredentials has been removed](nodejs.symbol.crypto.createcredentials.html)


## Data

This page is generated from [`registry/nodejs.json`](https://github.com/velella-sh/offing/blob/main/registry/nodejs.json), rule `nodejs.runtime.eol-24`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/nodejs.runtime.eol-24.html",
      "url": "https://velella.sh/offing/rules/nodejs.runtime.eol-24.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/nodejs.runtime.eol-24.html",
      "headline": "Node.js 24 reaches end-of-life on 2028-04-30 — dates, impact, migration",
      "description": "Node.js 24 is scheduled to stop receiving security and bug fixes on 2028-04-30, according to the Node.js Release Working Group schedule.",
      "inLanguage": "en",
      "dateModified": "2026-12-13",
      "keywords": [
        "scheduled-end-of-life",
        "nodejs",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Node.js 24 reaches end-of-life on 2028-04-30",
        "identifier": "pkg:github/nodejs/node"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node.js Release Working Group schedule",
          "url": "https://raw.githubusercontent.com/nodejs/Release/main/schedule.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Node.js 24.11.0 LTS announcement and support schedule",
          "url": "https://raw.githubusercontent.com/nodejs/nodejs.org/main/apps/site/pages/en/blog/release/v24.11.0.md"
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
      "@id": "https://velella.sh/offing/rules/nodejs.runtime.eol-24.html#faq",
      "url": "https://velella.sh/offing/rules/nodejs.runtime.eol-24.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/nodejs/node?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2028-04-30. Affected versions: vers:semver/>=24.0.0|\u003c25.0.0. Source: Node.js Release Working Group schedule (https://raw.githubusercontent.com/nodejs/Release/main/schedule.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/nodejs/node?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Node.js 26 LTS or later"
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
