---
title: "Aurora PostgreSQL 15.10 Extended Support end — dates, impact, migration"
description: "AWS lists 15.10 as eligible for paid Extended Support through February 28, 2031. Eligibility for other Aurora PostgreSQL 15 minor lines was undetermined in the archived calendar."
layout: doc
permalink: "/rules/database.aurora-15-extended.html"
canonical_url: "https://velella.sh/offing/rules/database.aurora-15-extended.html"
image: "/assets/og/database.aurora-15-extended.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/database.aurora-15-extended.json"
---

# Aurora PostgreSQL 15.10 Extended Support end

**End of extended support** as of 2031-02-28. Source: [Aurora PostgreSQL release calendar](https://docs.aws.amazon.com/AmazonRDS/latest/AuroraPostgreSQLReleaseNotes/aurorapostgresql-release-calendar.html).

Check a version:

```bash
offing check pkg:generic/aws-aurora/postgresql
```

AWS lists 15.10 as eligible for paid Extended Support through February 28, 2031. Eligibility for other Aurora PostgreSQL 15 minor lines was undetermined in the archived calendar.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of extended support |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/aws-aurora/postgresql` |
| Affected versions | `vers:semver/>=15.10.0\|<15.11.0` |
| Date from the source | 2031-02-28 |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `database.aurora-15-extended` |

## Sources

- [Aurora PostgreSQL release calendar](https://docs.aws.amazon.com/AmazonRDS/latest/AuroraPostgreSQLReleaseNotes/aurorapostgresql-release-calendar.html) (accessed 2026-12-06)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [Aurora PostgreSQL 15 standard support boundary](database.aurora-15-standard.html)
- [Aurora MySQL version 1 is past end of standard support](database.aws-aurora-mysql.end-of-support-5.6.html)
- [Aurora MySQL version 2 is past end of standard support](database.aws-aurora-mysql.end-of-support-5.7.html)
- [Aurora PostgreSQL 11 is past end of standard support](database.aws-aurora-postgresql.end-of-support-11.html)
- [Aurora PostgreSQL 12 is past end of standard support](database.aws-aurora-postgresql.end-of-support-12.html)
- [Aurora PostgreSQL 13 is past end of standard support](database.aws-aurora-postgresql.end-of-support-13.html)
- [Aurora PostgreSQL 14 reaches end of standard support on 2027-02-28](database.aws-aurora-postgresql.scheduled-end-of-support-14.html)
- [ElastiCache for Redis OSS 4 is past end of standard support](database.aws-elasticache-redis.end-of-support-4.html)


## Data

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.aurora-15-extended`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.aurora-15-extended.html",
      "url": "https://velella.sh/offing/rules/database.aurora-15-extended.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.aurora-15-extended.html",
      "headline": "Aurora PostgreSQL 15.10 Extended Support end — dates, impact, migration",
      "description": "AWS lists 15.10 as eligible for paid Extended Support through February 28, 2031. Eligibility for other Aurora PostgreSQL 15 minor lines was undetermined in the archived calendar.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-extended-support",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Aurora PostgreSQL 15.10 Extended Support end",
        "identifier": "pkg:generic/aws-aurora/postgresql"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Aurora PostgreSQL release calendar",
          "url": "https://docs.aws.amazon.com/AmazonRDS/latest/AuroraPostgreSQLReleaseNotes/aurorapostgresql-release-calendar.html"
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
      "@id": "https://velella.sh/offing/rules/database.aurora-15-extended.html#faq",
      "url": "https://velella.sh/offing/rules/database.aurora-15-extended.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/aws-aurora/postgresql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of extended support as of 2031-02-28. Affected versions: vers:semver/>=15.10.0|\u003c15.11.0. Source: Aurora PostgreSQL release calendar (https://docs.aws.amazon.com/AmazonRDS/latest/AuroraPostgreSQLReleaseNotes/aurorapostgresql-release-calendar.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/aws-aurora/postgresql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/aws-aurora/postgresql."
          }
        }
      ]
    }
  ]
}
</script>
