---
title: "Deno LTS 2.9 maintenance ends on 2027-01-31 — dates, impact, migration"
description: "The Deno LTS table schedules maintenance for the 2.9 LTS line, starting at 2.9.3, through 2027-01-31. After that date the LTS channel moves on and 2.9 no longer receives LTS backports."
layout: doc
permalink: "/rules/deno.runtime.lts-2-9.scheduled-end-of-support.html"
canonical_url: "https://velella.sh/offing/rules/deno.runtime.lts-2-9.scheduled-end-of-support.html"
image: "/assets/og/deno.runtime.lts-2-9.scheduled-end-of-support.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/deno.runtime.lts-2-9.scheduled-end-of-support.json"
---

# Deno LTS 2.9 maintenance ends on 2027-01-31

**Scheduled end of life** as of 2027-01-31. Replacement: The next Deno LTS line or current stable. Source: [Deno stability and releases (LTS)](https://docs.deno.com/runtime/fundamentals/stability_and_releases/).

Check a version:

```bash
offing check pkg:github/denoland/deno
```

The Deno LTS table schedules maintenance for the 2.9 LTS line, starting at 2.9.3, through 2027-01-31. After that date the LTS channel moves on and 2.9 no longer receives LTS backports.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `deno` |
| Component | `pkg:github/denoland/deno` |
| Affected versions | `vers:semver/>=2.9.3\|<2.10.0` |
| Date from the source | 2027-01-31 |
| Replacement | The next Deno LTS line or current stable |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-12-06 by unreviewed |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `deno.runtime.lts-2-9.scheduled-end-of-support` |

## Sources

- [Deno stability and releases (LTS)](https://docs.deno.com/runtime/fundamentals/stability_and_releases/) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep deno.json / deno.jsonc, CI setup, and deployment pins on one Deno release channel.

**Steps**

1. **Upgrade Deno runtime.** Update the Deno version pin to a currently maintained release (stable or LTS) using the project's existing install path.

**Verification**

- `deno --version`: Confirm active Deno runtime version.

## Detected by

The `deno` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Deno 0.x pre-release is end-of-life](deno.runtime.eol-0.x.html)
- [Deno 1.x is end-of-life](deno.runtime.eol-1.x.html)
- [Deno LTS 2.1 is no longer maintained](deno.runtime.lts-2-1.end-of-support.html)
- [Deno LTS 2.2 is no longer maintained](deno.runtime.lts-2-2.end-of-support.html)
- [Deno LTS 2.5 is no longer maintained](deno.runtime.lts-2-5.end-of-support.html)

### Same ecosystem

- [Bun 0.x pre-release is end-of-life](deno.bun.runtime.eol-0.x.html)
- [Bun 1.0.x is end-of-life](deno.bun.runtime.eol-1.0.html)


## Data

This page is generated from [`registry/deno.json`](https://github.com/velella-sh/offing/blob/main/registry/deno.json), rule `deno.runtime.lts-2-9.scheduled-end-of-support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/deno.runtime.lts-2-9.scheduled-end-of-support.html",
      "url": "https://velella.sh/offing/rules/deno.runtime.lts-2-9.scheduled-end-of-support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/deno.runtime.lts-2-9.scheduled-end-of-support.html",
      "headline": "Deno LTS 2.9 maintenance ends on 2027-01-31 — dates, impact, migration",
      "description": "The Deno LTS table schedules maintenance for the 2.9 LTS line, starting at 2.9.3, through 2027-01-31. After that date the LTS channel moves on and 2.9 no longer receives LTS backports.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "deno",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Deno LTS 2.9 maintenance ends on 2027-01-31",
        "identifier": "pkg:github/denoland/deno"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Deno stability and releases (LTS)",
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
      "@id": "https://velella.sh/offing/rules/deno.runtime.lts-2-9.scheduled-end-of-support.html#faq",
      "url": "https://velella.sh/offing/rules/deno.runtime.lts-2-9.scheduled-end-of-support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/denoland/deno?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-01-31. Affected versions: vers:semver/>=2.9.3|\u003c2.10.0. Source: Deno stability and releases (LTS) (https://docs.deno.com/runtime/fundamentals/stability_and_releases/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/denoland/deno?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "The next Deno LTS line or current stable"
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
