---
title: "Ubuntu 24.04 LTS standard support ends in 2029-05 — dates, impact, migration"
description: "Canonical lists Ubuntu 24.04 LTS standard security maintenance through 2029-05."
layout: doc
permalink: "/rules/container.host-ubuntu.eol-24.04.html"
canonical_url: "https://velella.sh/offing/rules/container.host-ubuntu.eol-24.04.html"
image: "/assets/og/container.host-ubuntu.eol-24.04.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/container.host-ubuntu.eol-24.04.json"
---

# Ubuntu 24.04 LTS standard support ends in 2029-05

**Scheduled end of life** as of 2029-05-31. Replacement: Ubuntu 26.04 LTS. Source: [Ubuntu release cycle](https://ubuntu.com/about/release-cycle).

Check a version:

```bash
offing check pkg:generic/ubuntu
```

Canonical lists Ubuntu 24.04 LTS standard security maintenance through 2029-05.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:generic/ubuntu` |
| Affected versions | `vers:semver/>=24.4.0\|<24.5.0` |
| Date from the source | 2029-05-31 |
| Replacement | Ubuntu 26.04 LTS |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-09 by ebb-gates@9, drafted by the `distro-ubuntu` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `container.host-ubuntu.eol-24.04` |

## Sources

- [Ubuntu release cycle](https://ubuntu.com/about/release-cycle) (accessed 2026-12-09)
- [distro-info-data Ubuntu releases](https://salsa.debian.org/debian/distro-info-data/-/raw/main/ubuntu.csv) (accessed 2026-12-09)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Ubuntu 22.04 LTS standard support ends in 2027-05](container.host-ubuntu.eol-22.04.html)
- [Ubuntu releases before 22.04 LTS are past standard support](container.host-ubuntu.eol-22.04-and-older.html)
- [Ubuntu 26.04 LTS standard support ends in 2031-05](container.host-ubuntu.eol-26.04.html)
- [Ubuntu 26.10 standard support ends in 2027-07](container.host-ubuntu.eol-26.10.html)
- [Ubuntu 20.04 LTS extended support ends on 2035-05-31](container.host-ubuntu.extended-support-20.04.html)
- [Ubuntu 22.04 LTS extended support ends on 2037-05-31](container.host-ubuntu.extended-support-22.04.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-ubuntu.eol-24.04`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-ubuntu.eol-24.04.html",
      "url": "https://velella.sh/offing/rules/container.host-ubuntu.eol-24.04.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-ubuntu.eol-24.04.html",
      "headline": "Ubuntu 24.04 LTS standard support ends in 2029-05 — dates, impact, migration",
      "description": "Canonical lists Ubuntu 24.04 LTS standard security maintenance through 2029-05.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Ubuntu 24.04 LTS standard support ends in 2029-05",
        "identifier": "pkg:generic/ubuntu"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Ubuntu release cycle",
          "url": "https://ubuntu.com/about/release-cycle"
        },
        {
          "@type": "CreativeWork",
          "name": "distro-info-data Ubuntu releases",
          "url": "https://salsa.debian.org/debian/distro-info-data/-/raw/main/ubuntu.csv"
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
      "@id": "https://velella.sh/offing/rules/container.host-ubuntu.eol-24.04.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-ubuntu.eol-24.04.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/ubuntu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2029-05-31. Affected versions: vers:semver/>=24.4.0|\u003c24.5.0. Source: Ubuntu release cycle (https://ubuntu.com/about/release-cycle)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/ubuntu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Ubuntu 26.04 LTS"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/ubuntu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/ubuntu."
          }
        }
      ]
    }
  ]
}
</script>
