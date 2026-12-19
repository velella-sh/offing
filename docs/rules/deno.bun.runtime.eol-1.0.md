---
title: "Bun 1.0.x is end-of-life — dates, impact, migration"
description: "Bun 1.0.x was superseded by Bun 1.1.0 and is end-of-life."
layout: doc
permalink: "/rules/deno.bun.runtime.eol-1.0.html"
canonical_url: "https://velella.sh/offing/rules/deno.bun.runtime.eol-1.0.html"
image: "/assets/og/deno.bun.runtime.eol-1.0.svg"
review_date: "2026-12-03"
last_modified_at: "2026-12-03"
json_twin: "/rules/deno.bun.runtime.eol-1.0.json"
---

# Bun 1.0.x is end-of-life

**End of life** as of 2024-04-01. Replacement: Bun 1.4.5 or the current stable release. Source: [Bun 1.1.0 Release](https://github.com/oven-sh/bun/releases/tag/bun-v1.1.0).

Check a version:

```bash
offing check pkg:github/oven-sh/bun
```

Bun 1.0.x was superseded by Bun 1.1.0 and is end-of-life.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `deno` |
| Component | `pkg:github/oven-sh/bun` |
| Affected versions | `vers:semver/>=1.0.0\|<1.1.0` |
| Date from the source | 2024-04-01 |
| Replacement | Bun 1.4.5 or the current stable release |
| Evidence last seen | 2026-10-26 |
| Reviewed | 2026-12-03 by codex-agent |
| Review due | 2027-03-03 (90 days after the last review) |
| Rule ID | `deno.bun.runtime.eol-1.0` |

## Sources

- [Bun 1.1.0 Release](https://github.com/oven-sh/bun/releases/tag/bun-v1.1.0) (accessed 2026-12-03)
- [Bun v1.4.5 security release](https://bun.com/blog/release-notes/bun-v1.4.5) (accessed 2026-12-03)

## Migration

**Constraints**

- Use the current stable Bun release.

**Steps**

1. **Upgrade Bun runtime.** Update the project’s Bun version pin and CI to the current stable Bun release.

**Verification**

- `bun --version`: Confirm active Bun runtime version.

## Detected by

The `deno` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Bun 0.x pre-release is end-of-life](deno.bun.runtime.eol-0.x.html)

### Same ecosystem

- [Deno 0.x pre-release is end-of-life](deno.runtime.eol-0.x.html)
- [Deno 1.x is end-of-life](deno.runtime.eol-1.x.html)
- [Deno LTS 2.1 is no longer maintained](deno.runtime.lts-2-1.end-of-support.html)
- [Deno LTS 2.2 is no longer maintained](deno.runtime.lts-2-2.end-of-support.html)
- [Deno LTS 2.5 is no longer maintained](deno.runtime.lts-2-5.end-of-support.html)
- [Deno LTS 2.9 maintenance ends on 2027-01-31](deno.runtime.lts-2-9.scheduled-end-of-support.html)


## Data

This page is generated from [`registry/deno.json`](https://github.com/velella-sh/offing/blob/main/registry/deno.json), rule `deno.bun.runtime.eol-1.0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/deno.bun.runtime.eol-1.0.html",
      "url": "https://velella.sh/offing/rules/deno.bun.runtime.eol-1.0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/deno.bun.runtime.eol-1.0.html",
      "headline": "Bun 1.0.x is end-of-life — dates, impact, migration",
      "description": "Bun 1.0.x was superseded by Bun 1.1.0 and is end-of-life.",
      "inLanguage": "en",
      "dateModified": "2026-12-03",
      "keywords": [
        "end-of-life",
        "deno",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Bun 1.0.x is end-of-life",
        "identifier": "pkg:github/oven-sh/bun"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Bun 1.1.0 Release",
          "url": "https://github.com/oven-sh/bun/releases/tag/bun-v1.1.0"
        },
        {
          "@type": "CreativeWork",
          "name": "Bun v1.4.5 security release",
          "url": "https://bun.com/blog/release-notes/bun-v1.4.5"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/deno.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/deno.bun.runtime.eol-1.0.html#faq",
      "url": "https://velella.sh/offing/rules/deno.bun.runtime.eol-1.0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/oven-sh/bun?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2024-04-01. Affected versions: vers:semver/>=1.0.0|\u003c1.1.0. Source: Bun 1.1.0 Release (https://github.com/oven-sh/bun/releases/tag/bun-v1.1.0)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/oven-sh/bun?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Bun 1.4.5 or the current stable release"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/oven-sh/bun?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/oven-sh/bun."
          }
        }
      ]
    }
  ]
}
</script>
