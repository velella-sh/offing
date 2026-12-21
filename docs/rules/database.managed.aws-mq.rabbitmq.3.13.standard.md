---
title: "Amazon MQ for RabbitMQ 3.13 reaches the end of standard support — dates, impact, migration"
description: "Amazon MQ for RabbitMQ lists 2027-06-15 as the standard support boundary for 3.13."
layout: doc
permalink: "/rules/database.managed.aws-mq.rabbitmq.3.13.standard.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.aws-mq.rabbitmq.3.13.standard.html"
image: "/assets/og/database.managed.aws-mq.rabbitmq.3.13.standard.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.managed.aws-mq.rabbitmq.3.13.standard.json"
---

# Amazon MQ for RabbitMQ 3.13 reaches the end of standard support

**Scheduled end of life** as of 2027-06-15. Source: [Amazon MQ for RabbitMQ calendar, 3.13: standard support](https://docs.aws.amazon.com/amazon-mq/latest/developer-guide/rabbitmq-version-support.html).

Check a version:

```bash
offing check pkg:generic/aws-mq/rabbitmq
```

Amazon MQ for RabbitMQ lists 2027-06-15 as the standard support boundary for 3.13.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/aws-mq/rabbitmq` |
| Affected versions | `vers:intdot/>=3.13\|<3.14` |
| Date from the source | 2027-06-15 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@29, drafted by the `managed-aws-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.managed.aws-mq.rabbitmq.3.13.standard` |

## Sources

- [Amazon MQ for RabbitMQ calendar, 3.13: standard support](https://docs.aws.amazon.com/amazon-mq/latest/developer-guide/rabbitmq-version-support.html) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Amazon MQ for RabbitMQ 3.12 reaches the end of standard support](database.managed.aws-mq.rabbitmq.3.12.standard.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.aws-mq.rabbitmq.3.13.standard`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.aws-mq.rabbitmq.3.13.standard.html",
      "url": "https://velella.sh/offing/rules/database.managed.aws-mq.rabbitmq.3.13.standard.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.aws-mq.rabbitmq.3.13.standard.html",
      "headline": "Amazon MQ for RabbitMQ 3.13 reaches the end of standard support — dates, impact, migration",
      "description": "Amazon MQ for RabbitMQ lists 2027-06-15 as the standard support boundary for 3.13.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Amazon MQ for RabbitMQ 3.13 reaches the end of standard support",
        "identifier": "pkg:generic/aws-mq/rabbitmq"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon MQ for RabbitMQ calendar, 3.13: standard support",
          "url": "https://docs.aws.amazon.com/amazon-mq/latest/developer-guide/rabbitmq-version-support.html"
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
      "@id": "https://velella.sh/offing/rules/database.managed.aws-mq.rabbitmq.3.13.standard.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.aws-mq.rabbitmq.3.13.standard.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/aws-mq/rabbitmq?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-06-15. Affected versions: vers:intdot/>=3.13|\u003c3.14. Source: Amazon MQ for RabbitMQ calendar, 3.13: standard support (https://docs.aws.amazon.com/amazon-mq/latest/developer-guide/rabbitmq-version-support.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/aws-mq/rabbitmq?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/aws-mq/rabbitmq."
          }
        }
      ]
    }
  ]
}
</script>
