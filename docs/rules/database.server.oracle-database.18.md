---
title: "Oracle Database 18 end of Premier Support — dates, impact, migration"
description: "Oracle Lifetime Support Policy for Technology Products publishes 2021-06 for the end of Premier Support of Oracle Database 18."
layout: doc
permalink: "/rules/database.server.oracle-database.18.html"
canonical_url: "https://velella.sh/offing/rules/database.server.oracle-database.18.html"
image: "/assets/og/database.server.oracle-database.18.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.server.oracle-database.18.json"
---

# Oracle Database 18 end of Premier Support

**End of active support** as of 2021-06-30. Source: [Oracle Lifetime Support Policy for Technology Products](https://www.oracle.com/assets/lsp-tech-chart-069290.pdf).

Check a version:

```bash
offing check pkg:generic/oracle-database
```

Oracle Lifetime Support Policy for Technology Products publishes 2021-06 for the end of Premier Support of Oracle Database 18.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of active support |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/oracle-database` |
| Affected versions | `vers:intdot/>=18\|<19` |
| Date from the source | 2021-06-30 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.server.oracle-database.18` |

## Sources

- [Oracle Lifetime Support Policy for Technology Products](https://www.oracle.com/assets/lsp-tech-chart-069290.pdf) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Oracle Database 21 end of Premier Support](database.server.oracle-database.21.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.server.oracle-database.18`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.server.oracle-database.18.html",
      "url": "https://velella.sh/offing/rules/database.server.oracle-database.18.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.server.oracle-database.18.html",
      "headline": "Oracle Database 18 end of Premier Support — dates, impact, migration",
      "description": "Oracle Lifetime Support Policy for Technology Products publishes 2021-06 for the end of Premier Support of Oracle Database 18.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-active-support",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Oracle Database 18 end of Premier Support",
        "identifier": "pkg:generic/oracle-database"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Oracle Lifetime Support Policy for Technology Products",
          "url": "https://www.oracle.com/assets/lsp-tech-chart-069290.pdf"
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
      "@id": "https://velella.sh/offing/rules/database.server.oracle-database.18.html#faq",
      "url": "https://velella.sh/offing/rules/database.server.oracle-database.18.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/oracle-database?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of active support as of 2021-06-30. Affected versions: vers:intdot/>=18|\u003c19. Source: Oracle Lifetime Support Policy for Technology Products (https://www.oracle.com/assets/lsp-tech-chart-069290.pdf)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/oracle-database?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/oracle-database."
          }
        }
      ]
    }
  ]
}
</script>
