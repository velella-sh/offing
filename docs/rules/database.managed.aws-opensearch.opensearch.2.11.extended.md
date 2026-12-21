---
title: "Amazon OpenSearch Service 2.11 to 2.17 reaches the end of extended support — dates, impact, migration"
description: "Amazon OpenSearch Service lists 2028-11-07 as the extended support boundary for 2.11 to 2.17."
layout: doc
permalink: "/rules/database.managed.aws-opensearch.opensearch.2.11.extended.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.aws-opensearch.opensearch.2.11.extended.html"
image: "/assets/og/database.managed.aws-opensearch.opensearch.2.11.extended.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.managed.aws-opensearch.opensearch.2.11.extended.json"
---

# Amazon OpenSearch Service 2.11 to 2.17 reaches the end of extended support

**End of extended support** as of 2028-11-07. Source: [Amazon OpenSearch Service calendar, 2.11 to 2.17: extended support](https://docs.aws.amazon.com/opensearch-service/latest/developerguide/what-is.html).

Check a version:

```bash
offing check pkg:generic/aws-opensearch/opensearch
```

Amazon OpenSearch Service lists 2028-11-07 as the extended support boundary for 2.11 to 2.17.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of extended support |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/aws-opensearch/opensearch` |
| Affected versions | `vers:intdot/>=2.11\|<2.18` |
| Date from the source | 2028-11-07 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@29, drafted by the `managed-aws-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.managed.aws-opensearch.opensearch.2.11.extended` |

## Sources

- [Amazon OpenSearch Service calendar, 2.11 to 2.17: extended support](https://docs.aws.amazon.com/opensearch-service/latest/developerguide/what-is.html) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Amazon OpenSearch Service 1.0 to 1.2 reaches the end of extended support](database.managed.aws-opensearch.opensearch.1.0.extended.html)
- [Amazon OpenSearch Service 1.0 to 1.2 reaches the end of standard support](database.managed.aws-opensearch.opensearch.1.0.standard.html)
- [Amazon OpenSearch Service 1.3 reaches the end of extended support](database.managed.aws-opensearch.opensearch.1.3.extended.html)
- [Amazon OpenSearch Service 1.3 reaches the end of standard support](database.managed.aws-opensearch.opensearch.1.3.standard.html)
- [Amazon OpenSearch Service 2.11 to 2.17 reaches the end of standard support](database.managed.aws-opensearch.opensearch.2.11.standard.html)
- [Amazon OpenSearch Service 2.19 reaches the end of extended support](database.managed.aws-opensearch.opensearch.2.19.extended.html)
- [Amazon OpenSearch Service 2.19 reaches the end of standard support](database.managed.aws-opensearch.opensearch.2.19.standard.html)
- [Amazon OpenSearch Service 2.3 to 2.9 reaches the end of extended support](database.managed.aws-opensearch.opensearch.2.3.extended.html)
- [Amazon OpenSearch Service 2.3 to 2.9 reaches the end of standard support](database.managed.aws-opensearch.opensearch.2.3.standard.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.aws-opensearch.opensearch.2.11.extended`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.aws-opensearch.opensearch.2.11.extended.html",
      "url": "https://velella.sh/offing/rules/database.managed.aws-opensearch.opensearch.2.11.extended.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.aws-opensearch.opensearch.2.11.extended.html",
      "headline": "Amazon OpenSearch Service 2.11 to 2.17 reaches the end of extended support — dates, impact, migration",
      "description": "Amazon OpenSearch Service lists 2028-11-07 as the extended support boundary for 2.11 to 2.17.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-extended-support",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Amazon OpenSearch Service 2.11 to 2.17 reaches the end of extended support",
        "identifier": "pkg:generic/aws-opensearch/opensearch"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon OpenSearch Service calendar, 2.11 to 2.17: extended support",
          "url": "https://docs.aws.amazon.com/opensearch-service/latest/developerguide/what-is.html"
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
      "@id": "https://velella.sh/offing/rules/database.managed.aws-opensearch.opensearch.2.11.extended.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.aws-opensearch.opensearch.2.11.extended.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/aws-opensearch/opensearch?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of extended support as of 2028-11-07. Affected versions: vers:intdot/>=2.11|\u003c2.18. Source: Amazon OpenSearch Service calendar, 2.11 to 2.17: extended support (https://docs.aws.amazon.com/opensearch-service/latest/developerguide/what-is.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/aws-opensearch/opensearch?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/aws-opensearch/opensearch."
          }
        }
      ]
    }
  ]
}
</script>
