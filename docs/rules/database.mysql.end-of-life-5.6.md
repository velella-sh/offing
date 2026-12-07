---
title: "MySQL 5.6 entered Oracle Sustaining Support — dates, impact, migration"
description: "Oracle moved MySQL 5.6 to Sustaining Support on 2021-02-01. This phase provides access to existing fixes and security updates."
layout: doc
permalink: "/rules/database.mysql.end-of-life-5.6.html"
canonical_url: "https://velella.sh/offing/rules/database.mysql.end-of-life-5.6.html"
image: "/assets/og/database.mysql.end-of-life-5.6.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/database.mysql.end-of-life-5.6.json"
---

# MySQL 5.6 entered Oracle Sustaining Support

**End of life** as of 2021-02-01. Replacement: MySQL 8.4 LTS or later. Source: [MySQL release retirement and upgrade notices](https://www.mysql.com/support/eol-notice.html).

Check a version:

```bash
offing check pkg:generic/mysql
```

Oracle moved MySQL 5.6 to Sustaining Support on 2021-02-01. This phase provides access to existing fixes and security updates.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `database` |
| Component | `pkg:generic/mysql` |
| Affected versions | `vers:semver/>=5.6.0\|<5.7.0` |
| Date from the source | 2021-02-01 |
| Replacement | MySQL 8.4 LTS or later |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by codex-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `database.mysql.end-of-life-5.6` |

## Sources

- [MySQL release retirement and upgrade notices](https://www.mysql.com/support/eol-notice.html) (accessed 2026-12-06)
- [MySQL supported platforms and lifecycle](https://www.mysql.com/support/supportedplatforms/database.html) (accessed 2026-12-06)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [MySQL 5.1 entered Oracle Sustaining Support](database.mysql.end-of-life-5.1.html)
- [MySQL 5.5 entered Oracle Sustaining Support](database.mysql.end-of-life-5.5.html)
- [MySQL 5.7 is end-of-life](database.mysql.end-of-life-5.7.html)
- [MySQL 8.0 is end-of-life](database.mysql.end-of-life-8.0.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.mysql.end-of-life-5.6`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.mysql.end-of-life-5.6.html",
      "url": "https://velella.sh/offing/rules/database.mysql.end-of-life-5.6.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.mysql.end-of-life-5.6.html",
      "headline": "MySQL 5.6 entered Oracle Sustaining Support — dates, impact, migration",
      "description": "Oracle moved MySQL 5.6 to Sustaining Support on 2021-02-01. This phase provides access to existing fixes and security updates.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "database",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "MySQL 5.6 entered Oracle Sustaining Support",
        "identifier": "pkg:generic/mysql"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "MySQL release retirement and upgrade notices",
          "url": "https://www.mysql.com/support/eol-notice.html"
        },
        {
          "@type": "CreativeWork",
          "name": "MySQL supported platforms and lifecycle",
          "url": "https://www.mysql.com/support/supportedplatforms/database.html"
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
      "@id": "https://velella.sh/offing/rules/database.mysql.end-of-life-5.6.html#faq",
      "url": "https://velella.sh/offing/rules/database.mysql.end-of-life-5.6.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/mysql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2021-02-01. Affected versions: vers:semver/>=5.6.0|\u003c5.7.0. Source: MySQL release retirement and upgrade notices (https://www.mysql.com/support/eol-notice.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/mysql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "MySQL 8.4 LTS or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/mysql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/mysql."
          }
        }
      ]
    }
  ]
}
</script>
