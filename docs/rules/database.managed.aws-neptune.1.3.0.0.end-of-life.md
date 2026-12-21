---
title: "Amazon Neptune 1.3.0.0 reaches end of life — dates, impact, migration"
description: "Amazon Neptune lists 2027-03-06 as the end of life for 1.3.0.0."
layout: doc
permalink: "/rules/database.managed.aws-neptune.1.3.0.0.end-of-life.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.aws-neptune.1.3.0.0.end-of-life.html"
image: "/assets/og/database.managed.aws-neptune.1.3.0.0.end-of-life.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.managed.aws-neptune.1.3.0.0.end-of-life.json"
---

# Amazon Neptune 1.3.0.0 reaches end of life

**Scheduled end of life** as of 2027-03-06. Source: [Amazon Neptune calendar, 1.3.0.0: end of life](https://docs.aws.amazon.com/neptune/latest/userguide/engine-releases.html).

Check a version:

```bash
offing check pkg:generic/aws-neptune
```

Amazon Neptune lists 2027-03-06 as the end of life for 1.3.0.0.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/aws-neptune` |
| Affected versions | `vers:intdot/1.3.0.0` |
| Date from the source | 2027-03-06 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@29, drafted by the `managed-aws-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.managed.aws-neptune.1.3.0.0.end-of-life` |

## Sources

- [Amazon Neptune calendar, 1.3.0.0: end of life](https://docs.aws.amazon.com/neptune/latest/userguide/engine-releases.html) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Amazon Neptune 1.0.2.0 reaches end of life](database.managed.aws-neptune.1.0.2.0.end-of-life.html)
- [Amazon Neptune 1.0.2.1 reaches end of life](database.managed.aws-neptune.1.0.2.1.end-of-life.html)
- [Amazon Neptune 1.0.2.2 reaches end of life](database.managed.aws-neptune.1.0.2.2.end-of-life.html)
- [Amazon Neptune 1.0.3.0 reaches end of life](database.managed.aws-neptune.1.0.3.0.end-of-life.html)
- [Amazon Neptune 1.0.4.0 reaches end of life](database.managed.aws-neptune.1.0.4.0.end-of-life.html)
- [Amazon Neptune 1.0.4.1 reaches end of life](database.managed.aws-neptune.1.0.4.1.end-of-life.html)
- [Amazon Neptune 1.0.4.2 reaches end of life](database.managed.aws-neptune.1.0.4.2.end-of-life.html)
- [Amazon Neptune 1.0.5.0 reaches end of life](database.managed.aws-neptune.1.0.5.0.end-of-life.html)
- [Amazon Neptune 1.0.5.1 reaches end of life](database.managed.aws-neptune.1.0.5.1.end-of-life.html)
- [Amazon Neptune 1.1.0.0 reaches end of life](database.managed.aws-neptune.1.1.0.0.end-of-life.html)
- [Amazon Neptune 1.1.1.0 reaches end of life](database.managed.aws-neptune.1.1.1.0.end-of-life.html)
- [Amazon Neptune 1.2.0.0 reaches end of life](database.managed.aws-neptune.1.2.0.0.end-of-life.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.aws-neptune.1.3.0.0.end-of-life`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.aws-neptune.1.3.0.0.end-of-life.html",
      "url": "https://velella.sh/offing/rules/database.managed.aws-neptune.1.3.0.0.end-of-life.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.aws-neptune.1.3.0.0.end-of-life.html",
      "headline": "Amazon Neptune 1.3.0.0 reaches end of life — dates, impact, migration",
      "description": "Amazon Neptune lists 2027-03-06 as the end of life for 1.3.0.0.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Amazon Neptune 1.3.0.0 reaches end of life",
        "identifier": "pkg:generic/aws-neptune"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon Neptune calendar, 1.3.0.0: end of life",
          "url": "https://docs.aws.amazon.com/neptune/latest/userguide/engine-releases.html"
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
      "@id": "https://velella.sh/offing/rules/database.managed.aws-neptune.1.3.0.0.end-of-life.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.aws-neptune.1.3.0.0.end-of-life.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/aws-neptune?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-03-06. Affected versions: vers:intdot/1.3.0.0. Source: Amazon Neptune calendar, 1.3.0.0: end of life (https://docs.aws.amazon.com/neptune/latest/userguide/engine-releases.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/aws-neptune?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/aws-neptune."
          }
        }
      ]
    }
  ]
}
</script>
