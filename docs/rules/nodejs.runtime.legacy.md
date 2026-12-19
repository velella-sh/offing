---
title: "Legacy Node.js runtime is end-of-life — dates, impact, migration"
description: "The supported release lines before Node.js 18 have all reached end of life. The last to do so was Node.js 16 on September 11, 2023."
layout: doc
permalink: "/rules/nodejs.runtime.legacy.html"
canonical_url: "https://velella.sh/offing/rules/nodejs.runtime.legacy.html"
image: "/assets/og/nodejs.runtime.legacy.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/nodejs.runtime.legacy.json"
---

# Legacy Node.js runtime is end-of-life

**End of life** as of 2023-09-11. Replacement: Node.js 22 LTS or later. Source: [Node.js end-of-life releases](https://nodejs.org/en/about/eol).

Check a version:

```bash
offing check pkg:github/nodejs/node
```

The supported release lines before Node.js 18 have all reached end of life. The last to do so was Node.js 16 on September 11, 2023.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | critical |
| Ecosystem | `nodejs` |
| Component | `pkg:github/nodejs/node` |
| Affected versions | `vers:semver/<18.0.0` |
| Date from the source | 2023-09-11 |
| Replacement | Node.js 22 LTS or later |
| Evidence last seen | 2026-10-13 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `nodejs.runtime.legacy` |

## Sources

- [Node.js end-of-life releases](https://nodejs.org/en/about/eol) (accessed 2026-12-05)
- [Node.js project confirms end of life of Node.js 18 and all older versions](https://nodejs.org/en/blog/announcements/node-18-eol-support) (accessed 2026-12-05)
- [Node.js release working group schedule](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) (accessed 2026-12-05)
- [Node.js 16 end-of-life announcement](https://nodejs.org/en/blog/announcements/nodejs16-eol) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep package metadata, local version files, CI matrices, and deployment runtimes on a mutually compatible Node.js release.
- Expect dependency and language compatibility changes when crossing multiple Node.js majors.

**Steps**

1. **Update the Node.js declaration.** Raise the reported engines or pinned runtime declaration to Node.js 22 LTS or later.
2. **Upgrade across supported majors.** Resolve dependency and runtime incompatibilities in supported-major increments before adopting the final target.
3. **Align runtime surfaces.** Update matching local version files, CI matrices, container images, and deployment configuration.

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
- [Node.js 24 reaches end-of-life on 2028-04-30](nodejs.runtime.eol-24.html)
- [Node.js 25 is end-of-life](nodejs.runtime.eol-25.html)
- [Node.js 26 reaches end-of-life on 2029-04-30](nodejs.runtime.eol-26.html)
- [Node.js 27 reaches end-of-life on 2030-04-30](nodejs.runtime.eol-27.html)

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

This page is generated from [`registry/nodejs.json`](https://github.com/velella-sh/offing/blob/main/registry/nodejs.json), rule `nodejs.runtime.legacy`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/nodejs.runtime.legacy.html",
      "url": "https://velella.sh/offing/rules/nodejs.runtime.legacy.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/nodejs.runtime.legacy.html",
      "headline": "Legacy Node.js runtime is end-of-life — dates, impact, migration",
      "description": "The supported release lines before Node.js 18 have all reached end of life. The last to do so was Node.js 16 on September 11, 2023.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "nodejs",
        "critical"
      ],
      "about": {
        "@type": "Thing",
        "name": "Legacy Node.js runtime is end-of-life",
        "identifier": "pkg:github/nodejs/node"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node.js end-of-life releases",
          "url": "https://nodejs.org/en/about/eol"
        },
        {
          "@type": "CreativeWork",
          "name": "Node.js project confirms end of life of Node.js 18 and all older versions",
          "url": "https://nodejs.org/en/blog/announcements/node-18-eol-support"
        },
        {
          "@type": "CreativeWork",
          "name": "Node.js release working group schedule",
          "url": "https://raw.githubusercontent.com/nodejs/Release/main/schedule.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Node.js 16 end-of-life announcement",
          "url": "https://nodejs.org/en/blog/announcements/nodejs16-eol"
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
      "@id": "https://velella.sh/offing/rules/nodejs.runtime.legacy.html#faq",
      "url": "https://velella.sh/offing/rules/nodejs.runtime.legacy.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/nodejs/node?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2023-09-11. Affected versions: vers:semver/\u003c18.0.0. Source: Node.js end-of-life releases (https://nodejs.org/en/about/eol)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/nodejs/node?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Node.js 22 LTS or later"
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
