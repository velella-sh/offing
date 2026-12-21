---
title: "AWS Glue Spark 0.9 reaches end of life — dates, impact, migration"
description: "AWS Glue Spark lists 2026-04-01 as the end of life for 0.9."
layout: doc
permalink: "/rules/database.managed.aws-glue.spark.0.9.end-of-life.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.aws-glue.spark.0.9.end-of-life.html"
image: "/assets/og/database.managed.aws-glue.spark.0.9.end-of-life.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.managed.aws-glue.spark.0.9.end-of-life.json"
---

# AWS Glue Spark 0.9 reaches end of life

**End of life** as of 2026-04-01. Source: [AWS Glue Spark calendar, 0.9: end of life](https://docs.aws.amazon.com/glue/latest/dg/glue-version-support-policy.html).

Check a version:

```bash
offing check pkg:generic/aws-glue/spark
```

AWS Glue Spark lists 2026-04-01 as the end of life for 0.9.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `database` |
| Component | `pkg:generic/aws-glue/spark` |
| Affected versions | `vers:intdot/>=0.9\|<0.10` |
| Date from the source | 2026-04-01 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@29, drafted by the `managed-aws-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.managed.aws-glue.spark.0.9.end-of-life` |

## Sources

- [AWS Glue Spark calendar, 0.9: end of life](https://docs.aws.amazon.com/glue/latest/dg/glue-version-support-policy.html) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [AWS Glue Spark 1.0 reaches end of life](database.managed.aws-glue.spark.1.0.end-of-life.html)
- [AWS Glue Spark 2.0 reaches end of life](database.managed.aws-glue.spark.2.0.end-of-life.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.aws-glue.spark.0.9.end-of-life`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.aws-glue.spark.0.9.end-of-life.html",
      "url": "https://velella.sh/offing/rules/database.managed.aws-glue.spark.0.9.end-of-life.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.aws-glue.spark.0.9.end-of-life.html",
      "headline": "AWS Glue Spark 0.9 reaches end of life — dates, impact, migration",
      "description": "AWS Glue Spark lists 2026-04-01 as the end of life for 0.9.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "database",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "AWS Glue Spark 0.9 reaches end of life",
        "identifier": "pkg:generic/aws-glue/spark"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "AWS Glue Spark calendar, 0.9: end of life",
          "url": "https://docs.aws.amazon.com/glue/latest/dg/glue-version-support-policy.html"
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
      "@id": "https://velella.sh/offing/rules/database.managed.aws-glue.spark.0.9.end-of-life.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.aws-glue.spark.0.9.end-of-life.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/aws-glue/spark?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2026-04-01. Affected versions: vers:intdot/>=0.9|\u003c0.10. Source: AWS Glue Spark calendar, 0.9: end of life (https://docs.aws.amazon.com/glue/latest/dg/glue-version-support-policy.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/aws-glue/spark?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/aws-glue/spark."
          }
        }
      ]
    }
  ]
}
</script>
