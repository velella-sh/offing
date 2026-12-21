---
title: "Apache Cassandra 3.11 end of life — dates, impact, migration"
description: "Apache Cassandra 5.0 release and 3.x end of life publishes 2024-09-05 for the end of life of Apache Cassandra 3.11."
layout: doc
permalink: "/rules/database.server.cassandra.3.11.html"
canonical_url: "https://velella.sh/offing/rules/database.server.cassandra.3.11.html"
image: "/assets/og/database.server.cassandra.3.11.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.server.cassandra.3.11.json"
---

# Apache Cassandra 3.11 end of life

**End of life** as of 2024-09-05. Source: [Apache Cassandra 5.0 release and 3.x end of life](https://cassandra.apache.org/_/blog/Apache-Cassandra-5.0-Announcement.html).

Check a version:

```bash
offing check pkg:generic/cassandra
```

Apache Cassandra 5.0 release and 3.x end of life publishes 2024-09-05 for the end of life of Apache Cassandra 3.11.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `database` |
| Component | `pkg:generic/cassandra` |
| Affected versions | `vers:intdot/>=3.11\|<3.12` |
| Date from the source | 2024-09-05 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.server.cassandra.3.11` |

## Sources

- [Apache Cassandra 5.0 release and 3.x end of life](https://cassandra.apache.org/_/blog/Apache-Cassandra-5.0-Announcement.html) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Apache Cassandra 3.0 end of life](database.server.cassandra.3.0.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.server.cassandra.3.11`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.server.cassandra.3.11.html",
      "url": "https://velella.sh/offing/rules/database.server.cassandra.3.11.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.server.cassandra.3.11.html",
      "headline": "Apache Cassandra 3.11 end of life — dates, impact, migration",
      "description": "Apache Cassandra 5.0 release and 3.x end of life publishes 2024-09-05 for the end of life of Apache Cassandra 3.11.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "database",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Apache Cassandra 3.11 end of life",
        "identifier": "pkg:generic/cassandra"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Apache Cassandra 5.0 release and 3.x end of life",
          "url": "https://cassandra.apache.org/_/blog/Apache-Cassandra-5.0-Announcement.html"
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
      "@id": "https://velella.sh/offing/rules/database.server.cassandra.3.11.html#faq",
      "url": "https://velella.sh/offing/rules/database.server.cassandra.3.11.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/cassandra?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2024-09-05. Affected versions: vers:intdot/>=3.11|\u003c3.12. Source: Apache Cassandra 5.0 release and 3.x end of life (https://cassandra.apache.org/_/blog/Apache-Cassandra-5.0-Announcement.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/cassandra?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/cassandra."
          }
        }
      ]
    }
  ]
}
</script>
