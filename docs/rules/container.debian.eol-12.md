---
title: "Debian 12 image long-term support ends on June 30, 2028 — dates, impact, migration"
description: "The Debian 12 Official Image uses the Bookworm release line. The Debian project schedules the end of Bookworm long-term support for June 30, 2028."
layout: doc
permalink: "/rules/container.debian.eol-12.html"
canonical_url: "https://velella.sh/offing/rules/container.debian.eol-12.html"
image: "/assets/og/container.debian.eol-12.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.debian.eol-12.json"
---

# Debian 12 image long-term support ends on June 30, 2028

**Scheduled end of life** as of 2028-06-30. Replacement: Debian 13 (trixie). Source: [Debian Bookworm release information](https://www.debian.org/releases/bookworm/).

Check a version:

```bash
offing check pkg:docker/library/debian
```

The Debian 12 Official Image uses the Bookworm release line. The Debian project schedules the end of Bookworm long-term support for June 30, 2028.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:docker/library/debian` |
| Affected versions | `vers:semver/>=12.0.0\|<13.0.0` |
| Date from the source | 2028-06-30 |
| Replacement | Debian 13 (trixie) |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.debian.eol-12` |

## Sources

- [Debian Bookworm release information](https://www.debian.org/releases/bookworm/) (accessed 2026-12-05)
- [Docker Official Images Debian library definition](https://github.com/docker-library/official-images/blob/c788a3606c4d0231711ae26d9e6de137e60d1002/library/debian) (accessed 2026-12-05)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Debian image release lines 11 and older are end-of-life](container.debian.eol-11-and-older.html)
- [Debian 13 image long-term support ends on 2030-06-30](container.debian.eol-13.html)
- [Debian image release line 10 Extended Long Term Support ends on 2029-06-30](container.debian.extended-support-10.html)
- [Debian image release line 11 Extended Long Term Support ends on 2031-06-30](container.debian.extended-support-11.html)

### Same ecosystem

- [Alpine Linux image release lines 3.20 and older are end-of-life](container.alpine.eol-3.20-and-older.html)
- [Alpine Linux image release line 3.21 is end-of-life](container.alpine.eol-3.21.html)
- [Caddy image release lines 1 and older are end-of-life](container.caddy.eol-1-and-older.html)
- [ClickHouse image release lines 26.2 and older are end-of-life](container.clickhouse.eol-26.2-and-older.html)
- [Couchbase Server image release lines 7.2 and older are end-of-life](container.couchbase.eol-7.2-and-older.html)
- [Apache CouchDB image release lines 3.3 and older are end-of-life](container.couchdb.eol-3.3-and-older.html)
- [The Dockerfile legacy "ENV key value" form is deprecated](container.dockerfile.legacy-env-format.html)
- [The Dockerfile MAINTAINER instruction is deprecated](container.dockerfile.maintainer.html)


## Data

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.debian.eol-12`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.debian.eol-12.html",
      "url": "https://velella.sh/offing/rules/container.debian.eol-12.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.debian.eol-12.html",
      "headline": "Debian 12 image long-term support ends on June 30, 2028 — dates, impact, migration",
      "description": "The Debian 12 Official Image uses the Bookworm release line. The Debian project schedules the end of Bookworm long-term support for June 30, 2028.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Debian 12 image long-term support ends on June 30, 2028",
        "identifier": "pkg:docker/library/debian"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Debian Bookworm release information",
          "url": "https://www.debian.org/releases/bookworm/"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Images Debian library definition",
          "url": "https://github.com/docker-library/official-images/blob/c788a3606c4d0231711ae26d9e6de137e60d1002/library/debian"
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
      "@id": "https://velella.sh/offing/rules/container.debian.eol-12.html#faq",
      "url": "https://velella.sh/offing/rules/container.debian.eol-12.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2028-06-30. Affected versions: vers:semver/>=12.0.0|\u003c13.0.0. Source: Debian Bookworm release information (https://www.debian.org/releases/bookworm/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:docker/library/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Debian 13 (trixie)"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/debian."
          }
        }
      ]
    }
  ]
}
</script>
