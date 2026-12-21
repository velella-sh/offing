---
title: "Windows Server 2019 end of Extended Support — dates, impact, migration"
description: "Windows Server 2019 lifecycle gives 2029-01-09 as the end of Extended Support date for Windows Server 2019."
layout: doc
permalink: "/rules/container.host-windows-server.end-of-extended-support-2019.html"
canonical_url: "https://velella.sh/offing/rules/container.host-windows-server.end-of-extended-support-2019.html"
image: "/assets/og/container.host-windows-server.end-of-extended-support-2019.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.host-windows-server.end-of-extended-support-2019.json"
---

# Windows Server 2019 end of Extended Support

**End of extended support** as of 2029-01-09. Source: [Windows Server 2019 lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/windows-server-2019).

Check a version:

```bash
offing check pkg:generic/windows-server
```

Windows Server 2019 lifecycle gives 2029-01-09 as the end of Extended Support date for Windows Server 2019.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of extended support |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:generic/windows-server` |
| Affected versions | `vers:intdot/2019` |
| Date from the source | 2029-01-09 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@27, drafted by the `os-releases` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.host-windows-server.end-of-extended-support-2019` |

## Sources

- [Windows Server 2019 lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/windows-server-2019) (accessed 2026-12-20)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Windows Server 2016 end of Mainstream Support](container.host-windows-server.end-of-active-support-2016.html)
- [Windows Server 2019 end of Mainstream Support](container.host-windows-server.end-of-active-support-2019.html)
- [Windows Server 2022 end of Mainstream Support](container.host-windows-server.end-of-active-support-2022.html)
- [Windows Server 2025 end of Mainstream Support](container.host-windows-server.end-of-active-support-2025.html)
- [Windows Server 2016 end of Extended Support](container.host-windows-server.end-of-extended-support-2016.html)
- [Windows Server 2022 end of Extended Support](container.host-windows-server.end-of-extended-support-2022.html)
- [Windows Server 2025 end of Extended Support](container.host-windows-server.end-of-extended-support-2025.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-windows-server.end-of-extended-support-2019`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-windows-server.end-of-extended-support-2019.html",
      "url": "https://velella.sh/offing/rules/container.host-windows-server.end-of-extended-support-2019.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-windows-server.end-of-extended-support-2019.html",
      "headline": "Windows Server 2019 end of Extended Support — dates, impact, migration",
      "description": "Windows Server 2019 lifecycle gives 2029-01-09 as the end of Extended Support date for Windows Server 2019.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-extended-support",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Windows Server 2019 end of Extended Support",
        "identifier": "pkg:generic/windows-server"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Windows Server 2019 lifecycle",
          "url": "https://learn.microsoft.com/en-us/lifecycle/products/windows-server-2019"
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
      "@id": "https://velella.sh/offing/rules/container.host-windows-server.end-of-extended-support-2019.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-windows-server.end-of-extended-support-2019.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/windows-server?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of extended support as of 2029-01-09. Affected versions: vers:intdot/2019. Source: Windows Server 2019 lifecycle (https://learn.microsoft.com/en-us/lifecycle/products/windows-server-2019)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/windows-server?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/windows-server."
          }
        }
      ]
    }
  ]
}
</script>
