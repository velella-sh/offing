---
title: "Deno 0.x pre-release is end-of-life — dates, impact, migration"
description: "Deno 0.x pre-release versions are obsolete and end-of-life following the release of Deno 1.0.0."
layout: doc
permalink: "/rules/deno.runtime.eol-0.x.html"
canonical_url: "https://velella.sh/offing/rules/deno.runtime.eol-0.x.html"
image: "/assets/og/deno.runtime.eol-0.x.svg"
review_date: "2026-11-28"
last_modified_at: "2026-11-28"
json_twin: "/rules/deno.runtime.eol-0.x.json"
---

# Deno 0.x pre-release is end-of-life

**End of life** as of 2020-05-13. Replacement: Deno 2.0 or later. Source: [Deno 1.0.0 Release](https://github.com/denoland/deno/releases/tag/v1.0.0).

Check a version:

```bash
offing check pkg:github/denoland/deno
```

Deno 0.x pre-release versions are obsolete and end-of-life following the release of Deno 1.0.0.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `deno` |
| Component | `pkg:github/denoland/deno` |
| Affected versions | `vers:semver/>=0.1.0\|<1.0.0` |
| Date from the source | 2020-05-13 |
| Replacement | Deno 2.0 or later |
| Evidence last seen | 2026-10-26 |
| Reviewed | 2026-11-28 by codex-agent |
| Review due | 2027-02-26 (90 days after the last review) |
| Rule ID | `deno.runtime.eol-0.x` |

## Sources

- [Deno 1.0.0 Release](https://github.com/denoland/deno/releases/tag/v1.0.0) (accessed 2026-11-28)
- [Deno release channels and LTS maintenance](https://docs.deno.com/runtime/fundamentals/stability_and_releases/) (accessed 2026-11-28)

## Migration

**Constraints**

- Upgrade to Deno 2.0 or later.

**Steps**

1. **Upgrade Deno runtime.** Update the Deno version pin in deno.json, deno.jsonc, or environment setup to Deno 2.0 or later.

**Verification**

- `deno --version`: Confirm active Deno runtime version.

## Detected by

The `deno` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Deno 1.x is end-of-life](deno.runtime.eol-1.x.html)
- [Deno LTS 2.1 is no longer maintained](deno.runtime.lts-2-1.end-of-support.html)
- [Deno LTS 2.2 is no longer maintained](deno.runtime.lts-2-2.end-of-support.html)
- [Deno LTS 2.5 is no longer maintained](deno.runtime.lts-2-5.end-of-support.html)
- [Deno LTS 2.9 maintenance ends on 2027-01-31](deno.runtime.lts-2-9.scheduled-end-of-support.html)

### Same ecosystem

- [Bun 0.x pre-release is end-of-life](deno.bun.runtime.eol-0.x.html)
- [Bun 1.0.x is end-of-life](deno.bun.runtime.eol-1.0.html)


## Data

This page is generated from [`registry/deno.json`](https://github.com/velella-sh/offing/blob/main/registry/deno.json), rule `deno.runtime.eol-0.x`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/deno.runtime.eol-0.x.html",
      "url": "https://velella.sh/offing/rules/deno.runtime.eol-0.x.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/deno.runtime.eol-0.x.html",
      "headline": "Deno 0.x pre-release is end-of-life — dates, impact, migration",
      "description": "Deno 0.x pre-release versions are obsolete and end-of-life following the release of Deno 1.0.0.",
      "inLanguage": "en",
      "dateModified": "2026-11-28",
      "keywords": [
        "end-of-life",
        "deno",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Deno 0.x pre-release is end-of-life",
        "identifier": "pkg:github/denoland/deno"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Deno 1.0.0 Release",
          "url": "https://github.com/denoland/deno/releases/tag/v1.0.0"
        },
        {
          "@type": "CreativeWork",
          "name": "Deno release channels and LTS maintenance",
          "url": "https://docs.deno.com/runtime/fundamentals/stability_and_releases/"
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
      "@id": "https://velella.sh/offing/rules/deno.runtime.eol-0.x.html#faq",
      "url": "https://velella.sh/offing/rules/deno.runtime.eol-0.x.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/denoland/deno?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2020-05-13. Affected versions: vers:semver/>=0.1.0|\u003c1.0.0. Source: Deno 1.0.0 Release (https://github.com/denoland/deno/releases/tag/v1.0.0)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/denoland/deno?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deno 2.0 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/denoland/deno?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/denoland/deno."
          }
        }
      ]
    }
  ]
}
</script>
