---
title: "Amazon MQ for ActiveMQ 5.18 reaches the end of standard support — dates, impact, migration"
description: "Amazon MQ for ActiveMQ lists 2027-03-15 as the standard support boundary for 5.18."
layout: doc
permalink: "/rules/database.managed.aws-mq.activemq.5.18.standard.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.aws-mq.activemq.5.18.standard.html"
image: "/assets/og/database.managed.aws-mq.activemq.5.18.standard.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.managed.aws-mq.activemq.5.18.standard.json"
---

# Amazon MQ for ActiveMQ 5.18 reaches the end of standard support

**Scheduled end of life** as of 2027-03-15. Source: [Amazon MQ for ActiveMQ calendar, 5.18: standard support](https://docs.aws.amazon.com/amazon-mq/latest/developer-guide/activemq-version-management.html).

Check a version:

```bash
offing check pkg:generic/aws-mq/activemq
```

Amazon MQ for ActiveMQ lists 2027-03-15 as the standard support boundary for 5.18.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/aws-mq/activemq` |
| Affected versions | `vers:intdot/>=5.18\|<5.19` |
| Date from the source | 2027-03-15 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@29, drafted by the `managed-aws-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.managed.aws-mq.activemq.5.18.standard` |

## Sources

- [Amazon MQ for ActiveMQ calendar, 5.18: standard support](https://docs.aws.amazon.com/amazon-mq/latest/developer-guide/activemq-version-management.html) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Amazon MQ for ActiveMQ 5.15 reaches the end of standard support](database.managed.aws-mq.activemq.5.15.standard.html)
- [Amazon MQ for ActiveMQ 5.16 reaches the end of standard support](database.managed.aws-mq.activemq.5.16.standard.html)
- [Amazon MQ for ActiveMQ 5.17 reaches the end of standard support](database.managed.aws-mq.activemq.5.17.standard.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.aws-mq.activemq.5.18.standard`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.aws-mq.activemq.5.18.standard.html",
      "url": "https://velella.sh/offing/rules/database.managed.aws-mq.activemq.5.18.standard.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.aws-mq.activemq.5.18.standard.html",
      "headline": "Amazon MQ for ActiveMQ 5.18 reaches the end of standard support — dates, impact, migration",
      "description": "Amazon MQ for ActiveMQ lists 2027-03-15 as the standard support boundary for 5.18.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Amazon MQ for ActiveMQ 5.18 reaches the end of standard support",
        "identifier": "pkg:generic/aws-mq/activemq"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon MQ for ActiveMQ calendar, 5.18: standard support",
          "url": "https://docs.aws.amazon.com/amazon-mq/latest/developer-guide/activemq-version-management.html"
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
      "@id": "https://velella.sh/offing/rules/database.managed.aws-mq.activemq.5.18.standard.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.aws-mq.activemq.5.18.standard.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/aws-mq/activemq?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-03-15. Affected versions: vers:intdot/>=5.18|\u003c5.19. Source: Amazon MQ for ActiveMQ calendar, 5.18: standard support (https://docs.aws.amazon.com/amazon-mq/latest/developer-guide/activemq-version-management.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/aws-mq/activemq?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/aws-mq/activemq."
          }
        }
      ]
    }
  ]
}
</script>
