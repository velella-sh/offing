---
title: "Fedora Linux 44 end of life — dates, impact, migration"
description: "Fedora Bodhi release record gives 2027-06-02 as the end of life date for Fedora Linux 44."
layout: doc
permalink: "/rules/container.host-fedora.end-of-life-44.html"
canonical_url: "https://velella.sh/offing/rules/container.host-fedora.end-of-life-44.html"
image: "/assets/og/container.host-fedora.end-of-life-44.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.host-fedora.end-of-life-44.json"
---

# Fedora Linux 44 end of life

**Scheduled end of life** as of 2027-06-02. Source: [Fedora Bodhi release record](https://bodhi.fedoraproject.org/releases/F44).

Check a version:

```bash
offing check pkg:generic/fedora
```

Fedora Bodhi release record gives 2027-06-02 as the end of life date for Fedora Linux 44.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:generic/fedora` |
| Affected versions | `vers:semver/>=44.0.0\|<45.0.0` |
| Date from the source | 2027-06-02 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@27, drafted by the `os-releases` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.host-fedora.end-of-life-44` |

## Sources

- [Fedora Bodhi release record](https://bodhi.fedoraproject.org/releases/F44) (accessed 2026-12-20)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Fedora Linux 41 end of life](container.host-fedora.end-of-life-41.html)
- [Fedora Linux 42 end of life](container.host-fedora.end-of-life-42.html)
- [Fedora Linux 43 end of life](container.host-fedora.end-of-life-43.html)
- [Fedora Linux 45 end of life](container.host-fedora.end-of-life-45.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-fedora.end-of-life-44`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-fedora.end-of-life-44.html",
      "url": "https://velella.sh/offing/rules/container.host-fedora.end-of-life-44.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-fedora.end-of-life-44.html",
      "headline": "Fedora Linux 44 end of life — dates, impact, migration",
      "description": "Fedora Bodhi release record gives 2027-06-02 as the end of life date for Fedora Linux 44.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Fedora Linux 44 end of life",
        "identifier": "pkg:generic/fedora"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Fedora Bodhi release record",
          "url": "https://bodhi.fedoraproject.org/releases/F44"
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
      "@id": "https://velella.sh/offing/rules/container.host-fedora.end-of-life-44.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-fedora.end-of-life-44.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/fedora?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-06-02. Affected versions: vers:semver/>=44.0.0|\u003c45.0.0. Source: Fedora Bodhi release record (https://bodhi.fedoraproject.org/releases/F44)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/fedora?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/fedora."
          }
        }
      ]
    }
  ]
}
</script>
