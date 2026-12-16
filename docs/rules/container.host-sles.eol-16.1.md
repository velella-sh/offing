---
title: "SLES 16.1 reaches end of life on 2028-11-30 — dates, impact, migration"
description: "The SUSE lifecycle page lists general support for SUSE Linux Enterprise Server 16.1 ending on November 30, 2028. Long-term support ends on November 30, 2031."
layout: doc
permalink: "/rules/container.host-sles.eol-16.1.html"
canonical_url: "https://velella.sh/offing/rules/container.host-sles.eol-16.1.html"
image: "/assets/og/container.host-sles.eol-16.1.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/container.host-sles.eol-16.1.json"
---

# SLES 16.1 reaches end of life on 2028-11-30

**Scheduled end of life** as of 2028-11-30. Source: [SUSE Linux Enterprise Server product lifecycle](https://www.suse.com/lifecycle/).

Check a version:

```bash
offing check pkg:generic/sles
```

The SUSE lifecycle page lists general support for SUSE Linux Enterprise Server 16.1 ending on November 30, 2028. Long-term support ends on November 30, 2031.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:generic/sles` |
| Affected versions | `vers:semver/>=16.1.0\|<16.2.0` |
| Date from the source | 2028-11-30 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-09 by ebb-gates@9, drafted by the `vendor-sles` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `container.host-sles.eol-16.1` |

## Sources

- [SUSE Linux Enterprise Server product lifecycle](https://www.suse.com/lifecycle/) (accessed 2026-12-09)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [SUSE Linux Enterprise Server 15 SP6 and older are past general support](container.host-sles.eol-15-sp6-and-older.html)
- [SLES 15.7 reaches end of life on 2031-07-31](container.host-sles.eol-15.7.html)
- [SLES 16.0 reaches end of life on 2027-11-30](container.host-sles.eol-16.0.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-sles.eol-16.1`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-sles.eol-16.1.html",
      "url": "https://velella.sh/offing/rules/container.host-sles.eol-16.1.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-sles.eol-16.1.html",
      "headline": "SLES 16.1 reaches end of life on 2028-11-30 — dates, impact, migration",
      "description": "The SUSE lifecycle page lists general support for SUSE Linux Enterprise Server 16.1 ending on November 30, 2028. Long-term support ends on November 30, 2031.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "SLES 16.1 reaches end of life on 2028-11-30",
        "identifier": "pkg:generic/sles"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "SUSE Linux Enterprise Server product lifecycle",
          "url": "https://www.suse.com/lifecycle/"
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
      "@id": "https://velella.sh/offing/rules/container.host-sles.eol-16.1.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-sles.eol-16.1.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/sles?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2028-11-30. Affected versions: vers:semver/>=16.1.0|\u003c16.2.0. Source: SUSE Linux Enterprise Server product lifecycle (https://www.suse.com/lifecycle/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/sles?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/sles."
          }
        }
      ]
    }
  ]
}
</script>
