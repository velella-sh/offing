---
title: "Is PostgreSQL Docker image end of life? — versions, dates, sources"
description: "Some PostgreSQL Docker image releases are end of life. PostgreSQL image major versions 13 and older are end-of-life as of 2025-11-13."
permalink: "/eol/docker-postgres.html"
canonical_url: "https://velella.sh/offing/eol/docker-postgres.html"
---

# Is PostgreSQL Docker image end of life?

**Some PostgreSQL Docker image releases are end of life.** PostgreSQL image major versions 13 and older are end-of-life as of 2025-11-13. This page lists 7 reviewed lifecycle rules for `pkg:docker/library/postgres`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:docker/library/postgres
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [PostgreSQL image major versions 13 and older are end-of-life](../rules/container.postgres.eol-13-and-older.html) | End of life | 2025-11-13 | `vers:semver/<14.0.0` | [PostgreSQL versioning policy](https://www.postgresql.org/support/versioning/), [Docker Official Image tags for PostgreSQL](https://github.com/docker-library/official-images/blob/master/library/postgres) |
| [PostgreSQL image release line 19 reaches end of life on 2031-11-19](../rules/container.postgres.eol-19.html) | Scheduled end of life | 2031-11-19 | `vers:semver/>=19.0.0\|<20.0.0` | [PostgreSQL versioning policy](https://www.postgresql.org/support/versioning/) |
| [PostgreSQL image release line 18 reaches end of life on 2030-11-14](../rules/container.postgres.eol-18.html) | Scheduled end of life | 2030-11-14 | `vers:semver/>=18.0.0\|<19.0.0` | [PostgreSQL versioning policy](https://www.postgresql.org/support/versioning/) |
| [PostgreSQL image release line 17 reaches end of life on 2029-11-08](../rules/container.postgres.eol-17.html) | Scheduled end of life | 2029-11-08 | `vers:semver/>=17.0.0\|<18.0.0` | [PostgreSQL versioning policy](https://www.postgresql.org/support/versioning/) |
| [PostgreSQL image release line 16 reaches end of life on 2028-11-09](../rules/container.postgres.eol-16.html) | Scheduled end of life | 2028-11-09 | `vers:semver/>=16.0.0\|<17.0.0` | [PostgreSQL versioning policy](https://www.postgresql.org/support/versioning/) |
| [PostgreSQL image release line 15 reaches end of life on 2027-11-11](../rules/container.postgres.eol-15.html) | Scheduled end of life | 2027-11-11 | `vers:semver/>=15.0.0\|<16.0.0` | [PostgreSQL versioning policy](https://www.postgresql.org/support/versioning/) |
| [PostgreSQL image release line 14 reaches end-of-life on 2026-11-12](../rules/container.postgres.eol-14-and-older.html) | Scheduled end of life | 2026-11-12 | `vers:semver/>=14.0.0\|<15.0.0` | [PostgreSQL release policy (vendor)](https://www.postgresql.org/support/versioning/), [Docker Official Image tags for PostgreSQL](https://github.com/docker-library/official-images/blob/master/library/postgres) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/docker-postgres.html#faq",
  "url": "https://velella.sh/offing/eol/docker-postgres.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is PostgreSQL Docker image end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some PostgreSQL Docker image releases are end of life. PostgreSQL image major versions 13 and older are end-of-life as of 2025-11-13. This page lists 7 reviewed lifecycle rules for pkg:docker/library/postgres, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check PostgreSQL Docker image?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:docker/library/postgres."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the PostgreSQL Docker image dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
