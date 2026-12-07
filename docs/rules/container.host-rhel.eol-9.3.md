---
title: "RHEL 9.3 is no longer supported — dates, impact, migration"
description: "Red Hat's retired life-cycle dates list RHEL 9.3 as retired on April 30, 2024, under the non-EUS minor release listing."
layout: doc
permalink: "/rules/container.host-rhel.eol-9.3.html"
canonical_url: "https://velella.sh/offing/rules/container.host-rhel.eol-9.3.html"
image: "/assets/og/container.host-rhel.eol-9.3.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.host-rhel.eol-9.3.json"
---

# RHEL 9.3 is no longer supported

**End of support** as of 2024-04-30. Source: [Red Hat retired release and Extended Update Support dates](https://access.redhat.com/kb/4038291).

Check a version:

```bash
offing check pkg:generic/rhel
```

Red Hat's retired life-cycle dates list RHEL 9.3 as retired on April 30, 2024, under the non-EUS minor release listing.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:generic/rhel` |
| Affected versions | `vers:semver/>=9.3.0\|<9.4.0` |
| Date from the source | 2024-04-30 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by claude-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.host-rhel.eol-9.3` |

## Sources

- [Red Hat retired release and Extended Update Support dates](https://access.redhat.com/kb/4038291) (accessed 2026-12-05)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Red Hat Enterprise Linux 7 and older are past maintenance support](container.host-rhel.eol-7-and-older.html)
- [RHEL 8.3 is no longer supported](container.host-rhel.eol-8.3.html)
- [RHEL 8.5 is no longer supported](container.host-rhel.eol-8.5.html)
- [RHEL 8.7 is no longer supported](container.host-rhel.eol-8.7.html)
- [RHEL 8.9 is no longer supported](container.host-rhel.eol-8.9.html)
- [RHEL 9.1 is no longer supported](container.host-rhel.eol-9.1.html)
- [Red Hat Enterprise Linux 7 Extended Life Cycle Support ends on 2029-05-31](container.host-rhel.extended-support-7.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-rhel.eol-9.3`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-rhel.eol-9.3.html",
      "url": "https://velella.sh/offing/rules/container.host-rhel.eol-9.3.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-rhel.eol-9.3.html",
      "headline": "RHEL 9.3 is no longer supported — dates, impact, migration",
      "description": "Red Hat's retired life-cycle dates list RHEL 9.3 as retired on April 30, 2024, under the non-EUS minor release listing.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-support",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "RHEL 9.3 is no longer supported",
        "identifier": "pkg:generic/rhel"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Red Hat retired release and Extended Update Support dates",
          "url": "https://access.redhat.com/kb/4038291"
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
      "@id": "https://velella.sh/offing/rules/container.host-rhel.eol-9.3.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-rhel.eol-9.3.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/rhel?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2024-04-30. Affected versions: vers:semver/>=9.3.0|\u003c9.4.0. Source: Red Hat retired release and Extended Update Support dates (https://access.redhat.com/kb/4038291)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/rhel?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/rhel."
          }
        }
      ]
    }
  ]
}
</script>
