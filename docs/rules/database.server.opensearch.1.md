---
title: "OpenSearch 1 end of maintenance — dates, impact, migration"
description: "OpenSearch release schedule and maintenance policy publishes 2025-05-06 for the end of maintenance of OpenSearch 1."
layout: doc
permalink: "/rules/database.server.opensearch.1.html"
canonical_url: "https://velella.sh/offing/rules/database.server.opensearch.1.html"
image: "/assets/og/database.server.opensearch.1.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.server.opensearch.1.json"
---

# OpenSearch 1 end of maintenance

**End of life** as of 2025-05-06. Source: [OpenSearch release schedule and maintenance policy](https://opensearch.org/releases/).

Check a version:

```bash
offing check pkg:generic/opensearch
```

OpenSearch release schedule and maintenance policy publishes 2025-05-06 for the end of maintenance of OpenSearch 1.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `database` |
| Component | `pkg:generic/opensearch` |
| Affected versions | `vers:intdot/>=1\|<2` |
| Date from the source | 2025-05-06 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.server.opensearch.1` |

## Sources

- [OpenSearch release schedule and maintenance policy](https://opensearch.org/releases/) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.server.opensearch.1`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.server.opensearch.1.html",
      "url": "https://velella.sh/offing/rules/database.server.opensearch.1.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.server.opensearch.1.html",
      "headline": "OpenSearch 1 end of maintenance — dates, impact, migration",
      "description": "OpenSearch release schedule and maintenance policy publishes 2025-05-06 for the end of maintenance of OpenSearch 1.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "database",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "OpenSearch 1 end of maintenance",
        "identifier": "pkg:generic/opensearch"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "OpenSearch release schedule and maintenance policy",
          "url": "https://opensearch.org/releases/"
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
      "@id": "https://velella.sh/offing/rules/database.server.opensearch.1.html#faq",
      "url": "https://velella.sh/offing/rules/database.server.opensearch.1.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/opensearch?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2025-05-06. Affected versions: vers:intdot/>=1|\u003c2. Source: OpenSearch release schedule and maintenance policy (https://opensearch.org/releases/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/opensearch?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/opensearch."
          }
        }
      ]
    }
  ]
}
</script>
