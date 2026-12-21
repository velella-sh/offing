---
title: "Amazon MSK 2.4.1.1 reaches the end of standard support — dates, impact, migration"
description: "Amazon MSK lists 2024-06-08 as the standard support boundary for 2.4.1.1."
layout: doc
permalink: "/rules/database.managed.aws-msk.2.4.1.1.standard.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.aws-msk.2.4.1.1.standard.html"
image: "/assets/og/database.managed.aws-msk.2.4.1.1.standard.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.managed.aws-msk.2.4.1.1.standard.json"
---

# Amazon MSK 2.4.1.1 reaches the end of standard support

**End of support** as of 2024-06-08. Source: [Amazon MSK calendar, 2.4.1.1: standard support](https://docs.aws.amazon.com/msk/latest/developerguide/supported-kafka-versions.html).

Check a version:

```bash
offing check pkg:generic/aws-msk
```

Amazon MSK lists 2024-06-08 as the standard support boundary for 2.4.1.1.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `database` |
| Component | `pkg:generic/aws-msk` |
| Affected versions | `vers:intdot/2.4.1.1` |
| Date from the source | 2024-06-08 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@29, drafted by the `managed-aws-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.managed.aws-msk.2.4.1.1.standard` |

## Sources

- [Amazon MSK calendar, 2.4.1.1: standard support](https://docs.aws.amazon.com/msk/latest/developerguide/supported-kafka-versions.html) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Amazon MSK 1.1.1 reaches the end of standard support](database.managed.aws-msk.1.1.1.standard.html)
- [Amazon MSK 2.1.0 reaches the end of standard support](database.managed.aws-msk.2.1.0.standard.html)
- [Amazon MSK 2.2.1 reaches the end of standard support](database.managed.aws-msk.2.2.1.standard.html)
- [Amazon MSK 2.3.1 reaches the end of standard support](database.managed.aws-msk.2.3.1.standard.html)
- [Amazon MSK 2.4.1 reaches the end of standard support](database.managed.aws-msk.2.4.1.standard.html)
- [Amazon MSK 2.5.1 reaches the end of standard support](database.managed.aws-msk.2.5.1.standard.html)
- [Amazon MSK 2.6.0 reaches the end of standard support](database.managed.aws-msk.2.6.0.standard.html)
- [Amazon MSK 2.6.1 reaches the end of standard support](database.managed.aws-msk.2.6.1.standard.html)
- [Amazon MSK 2.6.2 reaches the end of standard support](database.managed.aws-msk.2.6.2.standard.html)
- [Amazon MSK 2.6.3 reaches the end of standard support](database.managed.aws-msk.2.6.3.standard.html)
- [Amazon MSK 2.7.0 reaches the end of standard support](database.managed.aws-msk.2.7.0.standard.html)
- [Amazon MSK 2.7.1 reaches the end of standard support](database.managed.aws-msk.2.7.1.standard.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.aws-msk.2.4.1.1.standard`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.aws-msk.2.4.1.1.standard.html",
      "url": "https://velella.sh/offing/rules/database.managed.aws-msk.2.4.1.1.standard.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.aws-msk.2.4.1.1.standard.html",
      "headline": "Amazon MSK 2.4.1.1 reaches the end of standard support — dates, impact, migration",
      "description": "Amazon MSK lists 2024-06-08 as the standard support boundary for 2.4.1.1.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-support",
        "database",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Amazon MSK 2.4.1.1 reaches the end of standard support",
        "identifier": "pkg:generic/aws-msk"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon MSK calendar, 2.4.1.1: standard support",
          "url": "https://docs.aws.amazon.com/msk/latest/developerguide/supported-kafka-versions.html"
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
      "@id": "https://velella.sh/offing/rules/database.managed.aws-msk.2.4.1.1.standard.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.aws-msk.2.4.1.1.standard.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/aws-msk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2024-06-08. Affected versions: vers:intdot/2.4.1.1. Source: Amazon MSK calendar, 2.4.1.1: standard support (https://docs.aws.amazon.com/msk/latest/developerguide/supported-kafka-versions.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/aws-msk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/aws-msk."
          }
        }
      ]
    }
  ]
}
</script>
