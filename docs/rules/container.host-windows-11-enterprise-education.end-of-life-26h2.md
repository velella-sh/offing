---
title: "Windows 11 Enterprise and Education 26H2 end of updates — dates, impact, migration"
description: "Windows 11 Enterprise and Education lifecycle gives 2029-10-09 as the end of updates date for Windows 11 Enterprise and Education 26H2."
layout: doc
permalink: "/rules/container.host-windows-11-enterprise-education.end-of-life-26h2.html"
canonical_url: "https://velella.sh/offing/rules/container.host-windows-11-enterprise-education.end-of-life-26h2.html"
image: "/assets/og/container.host-windows-11-enterprise-education.end-of-life-26h2.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.host-windows-11-enterprise-education.end-of-life-26h2.json"
---

# Windows 11 Enterprise and Education 26H2 end of updates

**Scheduled end of life** as of 2029-10-09. Source: [Windows 11 Enterprise and Education lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/windows-11-enterprise-and-education).

Check a version:

```bash
offing check pkg:generic/windows-11-enterprise-education
```

Windows 11 Enterprise and Education lifecycle gives 2029-10-09 as the end of updates date for Windows 11 Enterprise and Education 26H2.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:generic/windows-11-enterprise-education` |
| Affected versions | `vers:intdot/>=10.0.26300\|<10.0.26301` |
| Date from the source | 2029-10-09 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@27, drafted by the `os-releases` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.host-windows-11-enterprise-education.end-of-life-26h2` |

## Sources

- [Windows 11 Enterprise and Education lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/windows-11-enterprise-and-education) (accessed 2026-12-20)
- [Windows 11 release information](https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information) (accessed 2026-12-20)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Windows 11 Enterprise and Education 24H2 end of updates](container.host-windows-11-enterprise-education.end-of-life-24h2.html)
- [Windows 11 Enterprise and Education 25H2 end of updates](container.host-windows-11-enterprise-education.end-of-life-25h2.html)
- [Windows 11 Enterprise and Education 26H1 end of updates](container.host-windows-11-enterprise-education.end-of-life-26h1.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-windows-11-enterprise-education.end-of-life-26h2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-windows-11-enterprise-education.end-of-life-26h2.html",
      "url": "https://velella.sh/offing/rules/container.host-windows-11-enterprise-education.end-of-life-26h2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-windows-11-enterprise-education.end-of-life-26h2.html",
      "headline": "Windows 11 Enterprise and Education 26H2 end of updates — dates, impact, migration",
      "description": "Windows 11 Enterprise and Education lifecycle gives 2029-10-09 as the end of updates date for Windows 11 Enterprise and Education 26H2.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Windows 11 Enterprise and Education 26H2 end of updates",
        "identifier": "pkg:generic/windows-11-enterprise-education"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Windows 11 Enterprise and Education lifecycle",
          "url": "https://learn.microsoft.com/en-us/lifecycle/products/windows-11-enterprise-and-education"
        },
        {
          "@type": "CreativeWork",
          "name": "Windows 11 release information",
          "url": "https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information"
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
      "@id": "https://velella.sh/offing/rules/container.host-windows-11-enterprise-education.end-of-life-26h2.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-windows-11-enterprise-education.end-of-life-26h2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/windows-11-enterprise-education?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2029-10-09. Affected versions: vers:intdot/>=10.0.26300|\u003c10.0.26301. Source: Windows 11 Enterprise and Education lifecycle (https://learn.microsoft.com/en-us/lifecycle/products/windows-11-enterprise-and-education)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/windows-11-enterprise-education?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/windows-11-enterprise-education."
          }
        }
      ]
    }
  ]
}
</script>
