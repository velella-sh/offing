---
title: "Debian 13 full support ends on 2028-08-09 — dates, impact, migration"
description: "The Debian release page gives the initial three years of full Debian support for trixie until 2028-08-09. Long Term Support follows until 2030-06-30."
layout: doc
permalink: "/rules/container.host-debian.end-of-active-support-13.html"
canonical_url: "https://velella.sh/offing/rules/container.host-debian.end-of-active-support-13.html"
image: "/assets/og/container.host-debian.end-of-active-support-13.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/container.host-debian.end-of-active-support-13.json"
---

# Debian 13 full support ends on 2028-08-09

**End of active support** as of 2028-08-09. Source: [Debian 13 (trixie) release information](https://www.debian.org/releases/trixie/).

Check a version:

```bash
offing check pkg:generic/debian
```

The Debian release page gives the initial three years of full Debian support for trixie until 2028-08-09. Long Term Support follows until 2030-06-30.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of active support |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:generic/debian` |
| Affected versions | `vers:semver/>=13.0.0\|<14.0.0` |
| Date from the source | 2028-08-09 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-09 by ebb-gates@9, drafted by the `distro-debian` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `container.host-debian.end-of-active-support-13` |

## Sources

- [Debian 13 (trixie) release information](https://www.debian.org/releases/trixie/) (accessed 2026-12-09)
- [distro-info-data Debian releases](https://salsa.debian.org/debian/distro-info-data/-/raw/main/debian.csv) (accessed 2026-12-09)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Debian 12 full support ended](container.host-debian.end-of-active-support-12.html)
- [Debian 11 and older are end-of-life](container.host-debian.eol-11-and-older.html)
- [Debian 12 long-term support ends on June 30, 2028](container.host-debian.eol-12.html)
- [Debian 13 reaches end of life on 2030-06-30](container.host-debian.eol-13.html)
- [Debian 10 Extended Long Term Support ends on 2029-06-30](container.host-debian.extended-support-10.html)
- [Debian 11 Extended Long Term Support ends on 2031-06-30](container.host-debian.extended-support-11.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-debian.end-of-active-support-13`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-debian.end-of-active-support-13.html",
      "url": "https://velella.sh/offing/rules/container.host-debian.end-of-active-support-13.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-debian.end-of-active-support-13.html",
      "headline": "Debian 13 full support ends on 2028-08-09 — dates, impact, migration",
      "description": "The Debian release page gives the initial three years of full Debian support for trixie until 2028-08-09. Long Term Support follows until 2030-06-30.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "end-of-active-support",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Debian 13 full support ends on 2028-08-09",
        "identifier": "pkg:generic/debian"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Debian 13 (trixie) release information",
          "url": "https://www.debian.org/releases/trixie/"
        },
        {
          "@type": "CreativeWork",
          "name": "distro-info-data Debian releases",
          "url": "https://salsa.debian.org/debian/distro-info-data/-/raw/main/debian.csv"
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
      "@id": "https://velella.sh/offing/rules/container.host-debian.end-of-active-support-13.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-debian.end-of-active-support-13.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of active support as of 2028-08-09. Affected versions: vers:semver/>=13.0.0|\u003c14.0.0. Source: Debian 13 (trixie) release information (https://www.debian.org/releases/trixie/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/debian."
          }
        }
      ]
    }
  ]
}
</script>
