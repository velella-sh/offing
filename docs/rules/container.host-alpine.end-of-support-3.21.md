---
title: "Alpine Linux 3.21 main repository support ended — dates, impact, migration"
description: "The Alpine release schedule gives 2026-11-01 as the end of regular support for the main repository on the 3.21 branch. The community repository follows a separate support window."
layout: doc
permalink: "/rules/container.host-alpine.end-of-support-3.21.html"
canonical_url: "https://velella.sh/offing/rules/container.host-alpine.end-of-support-3.21.html"
image: "/assets/og/container.host-alpine.end-of-support-3.21.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/container.host-alpine.end-of-support-3.21.json"
---

# Alpine Linux 3.21 main repository support ended

**End of support** as of 2026-11-01. Source: [Alpine release branches](https://alpinelinux.org/releases/).

Check a version:

```bash
offing check pkg:generic/alpine
```

The Alpine release schedule gives 2026-11-01 as the end of regular support for the main repository on the 3.21 branch. The community repository follows a separate support window.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:generic/alpine` |
| Affected versions | `vers:semver/>=3.21.0\|<3.22.0` |
| Date from the source | 2026-11-01 |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `container.host-alpine.end-of-support-3.21` |

## Sources

- [Alpine release branches](https://alpinelinux.org/releases/) (accessed 2026-12-06)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Alpine Linux 3.20 and older are end-of-life](container.host-alpine.eol-3.20-and-older.html)
- [Alpine 3.22 main support ends](container.host-alpine.eol-3.22.html)
- [Alpine 3.23 main support ends](container.host-alpine.eol-3.23.html)
- [Alpine 3.24 main support ends](container.host-alpine.eol-3.24.html)

### Same ecosystem

- [Alpine Linux image release lines 3.20 and older are end-of-life](container.alpine.eol-3.20-and-older.html)
- [Alpine Linux image release line 3.21 is end-of-life](container.alpine.eol-3.21.html)
- [Caddy image release lines 1 and older are end-of-life](container.caddy.eol-1-and-older.html)
- [ClickHouse image release lines 26.2 and older are end-of-life](container.clickhouse.eol-26.2-and-older.html)
- [Couchbase Server image release lines 7.2 and older are end-of-life](container.couchbase.eol-7.2-and-older.html)
- [Apache CouchDB image release lines 3.3 and older are end-of-life](container.couchdb.eol-3.3-and-older.html)
- [Debian image release lines 11 and older are end-of-life](container.debian.eol-11-and-older.html)
- [Debian 12 image long-term support ends on June 30, 2028](container.debian.eol-12.html)


## Data

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-alpine.end-of-support-3.21`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-alpine.end-of-support-3.21.html",
      "url": "https://velella.sh/offing/rules/container.host-alpine.end-of-support-3.21.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-alpine.end-of-support-3.21.html",
      "headline": "Alpine Linux 3.21 main repository support ended — dates, impact, migration",
      "description": "The Alpine release schedule gives 2026-11-01 as the end of regular support for the main repository on the 3.21 branch. The community repository follows a separate support window.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Alpine Linux 3.21 main repository support ended",
        "identifier": "pkg:generic/alpine"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Alpine release branches",
          "url": "https://alpinelinux.org/releases/"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/container.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/container.host-alpine.end-of-support-3.21.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-alpine.end-of-support-3.21.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/alpine?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-11-01. Affected versions: vers:semver/>=3.21.0|\u003c3.22.0. Source: Alpine release branches (https://alpinelinux.org/releases/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/alpine?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/alpine."
          }
        }
      ]
    }
  ]
}
</script>
