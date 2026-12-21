---
title: "Valkey 8.0 end of security support — dates, impact, migration"
description: "Valkey releases and versioning publishes 2027-09-15 for the end of security support of Valkey 8.0."
layout: doc
permalink: "/rules/database.server.valkey.8.0.html"
canonical_url: "https://velella.sh/offing/rules/database.server.valkey.8.0.html"
image: "/assets/og/database.server.valkey.8.0.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.server.valkey.8.0.json"
---

# Valkey 8.0 end of security support

**Scheduled end of life** as of 2027-09-15. Source: [Valkey releases and versioning](https://valkey.io/topics/releases/).

Check a version:

```bash
offing check pkg:generic/valkey
```

Valkey releases and versioning publishes 2027-09-15 for the end of security support of Valkey 8.0.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/valkey` |
| Affected versions | `vers:intdot/>=8.0\|<8.1` |
| Date from the source | 2027-09-15 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.server.valkey.8.0` |

## Sources

- [Valkey releases and versioning](https://valkey.io/topics/releases/) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Valkey 7.2 end of security support](database.server.valkey.7.2.html)
- [Valkey 8.1 end of security support](database.server.valkey.8.1.html)
- [Valkey 9.0 end of security support](database.server.valkey.9.0.html)
- [Valkey 9.1 end of security support](database.server.valkey.9.1.html)
- [Valkey 9.2 end of security support](database.server.valkey.9.2.html)

### Same ecosystem

- [Aurora PostgreSQL 15.10 Extended Support end](database.aurora-15-extended.html)
- [Aurora PostgreSQL 15 standard support boundary](database.aurora-15-standard.html)
- [Aurora MySQL version 1 is past end of standard support](database.aws-aurora-mysql.end-of-support-5.6.html)
- [Aurora MySQL version 2 is past end of standard support](database.aws-aurora-mysql.end-of-support-5.7.html)
- [Aurora PostgreSQL 11 is past end of standard support](database.aws-aurora-postgresql.end-of-support-11.html)
- [Aurora PostgreSQL 12 is past end of standard support](database.aws-aurora-postgresql.end-of-support-12.html)
- [Aurora PostgreSQL 13 is past end of standard support](database.aws-aurora-postgresql.end-of-support-13.html)
- [Aurora PostgreSQL 14 reaches end of standard support on 2027-02-28](database.aws-aurora-postgresql.scheduled-end-of-support-14.html)


## Data

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.server.valkey.8.0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.server.valkey.8.0.html",
      "url": "https://velella.sh/offing/rules/database.server.valkey.8.0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.server.valkey.8.0.html",
      "headline": "Valkey 8.0 end of security support — dates, impact, migration",
      "description": "Valkey releases and versioning publishes 2027-09-15 for the end of security support of Valkey 8.0.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Valkey 8.0 end of security support",
        "identifier": "pkg:generic/valkey"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Valkey releases and versioning",
          "url": "https://valkey.io/topics/releases/"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/database.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/database.server.valkey.8.0.html#faq",
      "url": "https://velella.sh/offing/rules/database.server.valkey.8.0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/valkey?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-09-15. Affected versions: vers:intdot/>=8.0|\u003c8.1. Source: Valkey releases and versioning (https://valkey.io/topics/releases/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/valkey?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/valkey."
          }
        }
      ]
    }
  ]
}
</script>
