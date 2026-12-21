---
title: "AlmaLinux OS 10 end of active support — dates, impact, migration"
description: "AlmaLinux OS release notes gives 2030-05-31 as the end of active support date for AlmaLinux OS 10."
layout: doc
permalink: "/rules/container.host-almalinux.end-of-active-support-10.html"
canonical_url: "https://velella.sh/offing/rules/container.host-almalinux.end-of-active-support-10.html"
image: "/assets/og/container.host-almalinux.end-of-active-support-10.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.host-almalinux.end-of-active-support-10.json"
---

# AlmaLinux OS 10 end of active support

**End of active support** as of 2030-05-31. Source: [AlmaLinux OS release notes](https://wiki.almalinux.org/release-notes/).

Check a version:

```bash
offing check pkg:generic/almalinux
```

AlmaLinux OS release notes gives 2030-05-31 as the end of active support date for AlmaLinux OS 10.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of active support |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:generic/almalinux` |
| Affected versions | `vers:semver/>=10.0.0\|<11.0.0` |
| Date from the source | 2030-05-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@27, drafted by the `os-releases` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.host-almalinux.end-of-active-support-10` |

## Sources

- [AlmaLinux OS release notes](https://wiki.almalinux.org/release-notes/) (accessed 2026-12-20)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [AlmaLinux OS 8 end of active support](container.host-almalinux.end-of-active-support-8.html)
- [AlmaLinux OS 9 end of active support](container.host-almalinux.end-of-active-support-9.html)
- [AlmaLinux OS 10 end of security support](container.host-almalinux.end-of-life-10.html)
- [AlmaLinux OS 8 end of security support](container.host-almalinux.end-of-life-8.html)
- [AlmaLinux OS 9 end of security support](container.host-almalinux.end-of-life-9.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-almalinux.end-of-active-support-10`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-almalinux.end-of-active-support-10.html",
      "url": "https://velella.sh/offing/rules/container.host-almalinux.end-of-active-support-10.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-almalinux.end-of-active-support-10.html",
      "headline": "AlmaLinux OS 10 end of active support — dates, impact, migration",
      "description": "AlmaLinux OS release notes gives 2030-05-31 as the end of active support date for AlmaLinux OS 10.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-active-support",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "AlmaLinux OS 10 end of active support",
        "identifier": "pkg:generic/almalinux"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "AlmaLinux OS release notes",
          "url": "https://wiki.almalinux.org/release-notes/"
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
      "@id": "https://velella.sh/offing/rules/container.host-almalinux.end-of-active-support-10.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-almalinux.end-of-active-support-10.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/almalinux?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of active support as of 2030-05-31. Affected versions: vers:semver/>=10.0.0|\u003c11.0.0. Source: AlmaLinux OS release notes (https://wiki.almalinux.org/release-notes/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/almalinux?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/almalinux."
          }
        }
      ]
    }
  ]
}
</script>
