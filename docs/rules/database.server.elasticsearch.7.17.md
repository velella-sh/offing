---
title: "Elasticsearch 7.17 end of the Elastic Support Term — dates, impact, migration"
description: "Elastic Product and Version End of Life Policy publishes 2026-01-15 for the end of the Elastic Support Term of Elasticsearch 7.17."
layout: doc
permalink: "/rules/database.server.elasticsearch.7.17.html"
canonical_url: "https://velella.sh/offing/rules/database.server.elasticsearch.7.17.html"
image: "/assets/og/database.server.elasticsearch.7.17.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.server.elasticsearch.7.17.json"
---

# Elasticsearch 7.17 end of the Elastic Support Term

**End of support** as of 2026-01-15. Source: [Elastic Product and Version End of Life Policy](https://www.elastic.co/support/eol).

Check a version:

```bash
offing check pkg:generic/elasticsearch
```

Elastic Product and Version End of Life Policy publishes 2026-01-15 for the end of the Elastic Support Term of Elasticsearch 7.17.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `database` |
| Component | `pkg:generic/elasticsearch` |
| Affected versions | `vers:intdot/>=7.17\|<7.18` |
| Date from the source | 2026-01-15 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.server.elasticsearch.7.17` |

## Sources

- [Elastic Product and Version End of Life Policy](https://www.elastic.co/support/eol) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Elasticsearch 8 end of the Elastic Support Term](database.server.elasticsearch.8.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.server.elasticsearch.7.17`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.server.elasticsearch.7.17.html",
      "url": "https://velella.sh/offing/rules/database.server.elasticsearch.7.17.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.server.elasticsearch.7.17.html",
      "headline": "Elasticsearch 7.17 end of the Elastic Support Term — dates, impact, migration",
      "description": "Elastic Product and Version End of Life Policy publishes 2026-01-15 for the end of the Elastic Support Term of Elasticsearch 7.17.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-support",
        "database",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Elasticsearch 7.17 end of the Elastic Support Term",
        "identifier": "pkg:generic/elasticsearch"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Elastic Product and Version End of Life Policy",
          "url": "https://www.elastic.co/support/eol"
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
      "@id": "https://velella.sh/offing/rules/database.server.elasticsearch.7.17.html#faq",
      "url": "https://velella.sh/offing/rules/database.server.elasticsearch.7.17.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/elasticsearch?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-01-15. Affected versions: vers:intdot/>=7.17|\u003c7.18. Source: Elastic Product and Version End of Life Policy (https://www.elastic.co/support/eol)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/elasticsearch?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/elasticsearch."
          }
        }
      ]
    }
  ]
}
</script>
