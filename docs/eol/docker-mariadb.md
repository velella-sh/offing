---
title: "Is MariaDB end of life? — versions, dates, sources"
description: "Some MariaDB releases are end of life. MariaDB image release lines 10.10 and older are end-of-life as of 2026-07-06."
permalink: "/eol/docker-mariadb.html"
canonical_url: "https://velella.sh/offing/eol/docker-mariadb.html"
---

# Is MariaDB end of life?

**Some MariaDB releases are end of life.** MariaDB image release lines 10.10 and older are end-of-life as of 2026-07-06. This page lists 5 reviewed lifecycle rules for `pkg:docker/library/mariadb`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:docker/library/mariadb
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [MariaDB image release lines 10.10 and older are end-of-life](../rules/container.mariadb.eol-10.10-and-older.html) | End of life | 2026-07-06 | `vers:semver/<10.11.0` | [MariaDB release policy (vendor)](https://mariadb.org/about/#maintenance-policy), [Docker Official Image tags for mariadb](https://github.com/docker-library/official-images/blob/master/library/mariadb) |
| [MariaDB 12.3 image release line reaches end of life on 2029-06-12](../rules/container.mariadb.eol-12.3.html) | Scheduled end of life | 2029-06-12 | `vers:semver/>=12.3.0\|<12.4.0` | [MariaDB Foundation maintenance policy](https://mariadb.org/about/#maintenance-policy) |
| [MariaDB 11.4 image release line reaches end of life on 2029-05-29](../rules/container.mariadb.eol-11.4.html) | Scheduled end of life | 2029-05-29 | `vers:semver/>=11.4.0\|<11.5.0` | [MariaDB Foundation maintenance policy](https://mariadb.org/about/#maintenance-policy) |
| [MariaDB 11.8 image release line reaches end of life on 2028-06-04](../rules/container.mariadb.eol-11.8.html) | Scheduled end of life | 2028-06-04 | `vers:semver/>=11.8.0\|<11.9.0` | [MariaDB Foundation maintenance policy](https://mariadb.org/about/#maintenance-policy) |
| [MariaDB 10.11 image release line reaches end of life on 2028-02-16](../rules/container.mariadb.eol-10.11.html) | Scheduled end of life | 2028-02-16 | `vers:semver/>=10.11.0\|<10.12.0` | [MariaDB Foundation maintenance policy](https://mariadb.org/about/#maintenance-policy) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/docker-mariadb.html#faq",
  "url": "https://velella.sh/offing/eol/docker-mariadb.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is MariaDB end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some MariaDB releases are end of life. MariaDB image release lines 10.10 and older are end-of-life as of 2026-07-06. This page lists 5 reviewed lifecycle rules for pkg:docker/library/mariadb, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check MariaDB?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:docker/library/mariadb."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the MariaDB dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
