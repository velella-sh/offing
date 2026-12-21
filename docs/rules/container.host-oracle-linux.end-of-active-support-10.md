---
title: "Oracle Linux 10 end of Premier Support — dates, impact, migration"
description: "Oracle Lifetime Support Policy gives 2035-06 as the end of Premier Support date for Oracle Linux 10."
layout: doc
permalink: "/rules/container.host-oracle-linux.end-of-active-support-10.html"
canonical_url: "https://velella.sh/offing/rules/container.host-oracle-linux.end-of-active-support-10.html"
image: "/assets/og/container.host-oracle-linux.end-of-active-support-10.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.host-oracle-linux.end-of-active-support-10.json"
---

# Oracle Linux 10 end of Premier Support

**End of active support** as of 2035-06-30. Source: [Oracle Lifetime Support Policy](https://www.oracle.com/a/ocom/docs/elsp-lifetime-069338.pdf).

Check a version:

```bash
offing check pkg:generic/oracle-linux
```

Oracle Lifetime Support Policy gives 2035-06 as the end of Premier Support date for Oracle Linux 10.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of active support |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:generic/oracle-linux` |
| Affected versions | `vers:semver/>=10.0.0\|<11.0.0` |
| Date from the source | 2035-06-30 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@27, drafted by the `os-releases` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.host-oracle-linux.end-of-active-support-10` |

## Sources

- [Oracle Lifetime Support Policy](https://www.oracle.com/a/ocom/docs/elsp-lifetime-069338.pdf) (accessed 2026-12-20)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Oracle Linux 3 end of Premier Support](container.host-oracle-linux.end-of-active-support-3.html)
- [Oracle Linux 4 end of Premier Support](container.host-oracle-linux.end-of-active-support-4.html)
- [Oracle Linux 5 end of Premier Support](container.host-oracle-linux.end-of-active-support-5.html)
- [Oracle Linux 6 end of Premier Support](container.host-oracle-linux.end-of-active-support-6.html)
- [Oracle Linux 7 end of Premier Support](container.host-oracle-linux.end-of-active-support-7.html)
- [Oracle Linux 8 end of Premier Support](container.host-oracle-linux.end-of-active-support-8.html)
- [Oracle Linux 9 end of Premier Support](container.host-oracle-linux.end-of-active-support-9.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-oracle-linux.end-of-active-support-10`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-oracle-linux.end-of-active-support-10.html",
      "url": "https://velella.sh/offing/rules/container.host-oracle-linux.end-of-active-support-10.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-oracle-linux.end-of-active-support-10.html",
      "headline": "Oracle Linux 10 end of Premier Support — dates, impact, migration",
      "description": "Oracle Lifetime Support Policy gives 2035-06 as the end of Premier Support date for Oracle Linux 10.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-active-support",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Oracle Linux 10 end of Premier Support",
        "identifier": "pkg:generic/oracle-linux"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Oracle Lifetime Support Policy",
          "url": "https://www.oracle.com/a/ocom/docs/elsp-lifetime-069338.pdf"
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
      "@id": "https://velella.sh/offing/rules/container.host-oracle-linux.end-of-active-support-10.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-oracle-linux.end-of-active-support-10.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/oracle-linux?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of active support as of 2035-06-30. Affected versions: vers:semver/>=10.0.0|\u003c11.0.0. Source: Oracle Lifetime Support Policy (https://www.oracle.com/a/ocom/docs/elsp-lifetime-069338.pdf)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/oracle-linux?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/oracle-linux."
          }
        }
      ]
    }
  ]
}
</script>
