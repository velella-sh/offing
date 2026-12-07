---
title: "Is MySQL end of life? — versions, dates, sources"
description: "Some MySQL releases are end of life. MySQL 8.0 is end-of-life as of 2026-04-30. This page lists 5 reviewed lifecycle rules for pkg:generic/mysql, with the status, date, and source for each."
permalink: "/eol/mysql.html"
canonical_url: "https://velella.sh/offing/eol/mysql.html"
---

# Is MySQL end of life?

**Some MySQL releases are end of life.** MySQL 8.0 is end-of-life as of 2026-04-30. This page lists 5 reviewed lifecycle rules for `pkg:generic/mysql`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:generic/mysql
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [MySQL 8.0 is end-of-life](../rules/database.mysql.end-of-life-8.0.html) | End of life | 2026-04-30 | `vers:semver/>=8.0.0\|<8.1.0` | [MySQL supported platforms and lifecycle](https://www.mysql.com/support/supportedplatforms/database.html), [endoflife.date: MySQL](https://endoflife.date/mysql), [MySQL release retirement and upgrade notices](https://www.mysql.com/support/eol-notice.html) |
| [MySQL 5.7 is end-of-life](../rules/database.mysql.end-of-life-5.7.html) | End of life | 2023-10-31 | `vers:semver/>=5.7.0\|<5.8.0` | [MySQL supported platforms and lifecycle](https://www.mysql.com/support/supportedplatforms/database.html), [endoflife.date: MySQL](https://endoflife.date/mysql), [MySQL release retirement and upgrade notices](https://www.mysql.com/support/eol-notice.html) |
| [MySQL 5.6 entered Oracle Sustaining Support](../rules/database.mysql.end-of-life-5.6.html) | End of life | 2021-02-01 | `vers:semver/>=5.6.0\|<5.7.0` | [MySQL release retirement and upgrade notices](https://www.mysql.com/support/eol-notice.html), [MySQL supported platforms and lifecycle](https://www.mysql.com/support/supportedplatforms/database.html) |
| [MySQL 5.5 entered Oracle Sustaining Support](../rules/database.mysql.end-of-life-5.5.html) | End of life | 2018-12-31 | `vers:semver/>=5.5.0\|<5.6.0` | [MySQL release retirement and upgrade notices](https://www.mysql.com/support/eol-notice.html), [MySQL supported platforms and lifecycle](https://www.mysql.com/support/supportedplatforms/database.html) |
| [MySQL 5.1 entered Oracle Sustaining Support](../rules/database.mysql.end-of-life-5.1.html) | End of life | 2013-12-31 | `vers:semver/>=5.1.0\|<5.2.0` | [MySQL release retirement and upgrade notices](https://www.mysql.com/support/eol-notice.html), [MySQL supported platforms and lifecycle](https://www.mysql.com/support/supportedplatforms/database.html) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/mysql.html#faq",
  "url": "https://velella.sh/offing/eol/mysql.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is MySQL end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some MySQL releases are end of life. MySQL 8.0 is end-of-life as of 2026-04-30. This page lists 5 reviewed lifecycle rules for pkg:generic/mysql, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check MySQL?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:generic/mysql."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the MySQL dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
