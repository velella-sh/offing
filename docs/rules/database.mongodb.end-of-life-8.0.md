---
title: "MongoDB 8.0 reaches end of life on 2029-10-31 — dates, impact, migration"
description: "The MongoDB Server lifecycle schedule lists 2029-10-31 as the end of life date for MongoDB 8.0."
layout: doc
permalink: "/rules/database.mongodb.end-of-life-8.0.html"
canonical_url: "https://velella.sh/offing/rules/database.mongodb.end-of-life-8.0.html"
image: "/assets/og/database.mongodb.end-of-life-8.0.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/database.mongodb.end-of-life-8.0.json"
---

# MongoDB 8.0 reaches end of life on 2029-10-31

**Scheduled end of life** as of 2029-10-31. Source: [MongoDB Server lifecycle schedule](https://www.mongodb.com/legal/support-policy/lifecycles).

Check a version:

```bash
offing check pkg:generic/mongodb
```

The MongoDB Server lifecycle schedule lists 2029-10-31 as the end of life date for MongoDB 8.0.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/mongodb` |
| Affected versions | `vers:semver/>=8.0.0\|<8.1.0` |
| Date from the source | 2029-10-31 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by claude-agent |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `database.mongodb.end-of-life-8.0` |

## Sources

- [MongoDB Server lifecycle schedule](https://www.mongodb.com/legal/support-policy/lifecycles) (accessed 2026-12-05)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [MongoDB 3.0 is end-of-life](database.mongodb.end-of-life-3.0.html)
- [MongoDB 3.2 is end-of-life](database.mongodb.end-of-life-3.2.html)
- [MongoDB 3.4 is end-of-life](database.mongodb.end-of-life-3.4.html)
- [MongoDB 3.6 is end-of-life](database.mongodb.end-of-life-3.6.html)
- [MongoDB Server 4.0 is end-of-life](database.mongodb.end-of-life-4.0.html)
- [MongoDB Server 4.2 is end-of-life](database.mongodb.end-of-life-4.2.html)
- [MongoDB Server 4.4 is end-of-life](database.mongodb.end-of-life-4.4.html)
- [MongoDB Server 5.0 is end-of-life](database.mongodb.end-of-life-5.0.html)
- [MongoDB Server 5.1 is end-of-life](database.mongodb.end-of-life-5.1.html)
- [MongoDB Server 5.2 is end-of-life](database.mongodb.end-of-life-5.2.html)
- [MongoDB Server 5.3 is end-of-life](database.mongodb.end-of-life-5.3.html)
- [MongoDB Server 6.0 is end-of-life](database.mongodb.end-of-life-6.0.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.mongodb.end-of-life-8.0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.mongodb.end-of-life-8.0.html",
      "url": "https://velella.sh/offing/rules/database.mongodb.end-of-life-8.0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.mongodb.end-of-life-8.0.html",
      "headline": "MongoDB 8.0 reaches end of life on 2029-10-31 — dates, impact, migration",
      "description": "The MongoDB Server lifecycle schedule lists 2029-10-31 as the end of life date for MongoDB 8.0.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "MongoDB 8.0 reaches end of life on 2029-10-31",
        "identifier": "pkg:generic/mongodb"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "MongoDB Server lifecycle schedule",
          "url": "https://www.mongodb.com/legal/support-policy/lifecycles"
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
      "@id": "https://velella.sh/offing/rules/database.mongodb.end-of-life-8.0.html#faq",
      "url": "https://velella.sh/offing/rules/database.mongodb.end-of-life-8.0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/mongodb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2029-10-31. Affected versions: vers:semver/>=8.0.0|\u003c8.1.0. Source: MongoDB Server lifecycle schedule (https://www.mongodb.com/legal/support-policy/lifecycles)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/mongodb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/mongodb."
          }
        }
      ]
    }
  ]
}
</script>
