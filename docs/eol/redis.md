---
title: "Is Redis end of life? — versions, dates, sources"
description: "Some Redis releases are end of life. Redis 8.0 is end-of-life as of 2026-12-01. This page lists 11 reviewed lifecycle rules for pkg:generic/redis, with the status, date, and source for each."
permalink: "/eol/redis.html"
canonical_url: "https://velella.sh/offing/eol/redis.html"
---

# Is Redis end of life?

**Some Redis releases are end of life.** Redis 8.0 is end-of-life as of 2026-12-01. This page lists 11 reviewed lifecycle rules for `pkg:generic/redis`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:generic/redis
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Redis 8.0 is end-of-life](../rules/database.redis.end-of-life-8.0.html) | End of life | 2026-12-01 | `vers:semver/>=8.0.0\|<8.1.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis 8.6 is end-of-life](../rules/database.redis.end-of-life-8.6.html) | End of life | 2026-11-25 | `vers:semver/>=8.6.0\|<8.7.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis 8.4 is end-of-life](../rules/database.redis.end-of-life-8.4.html) | End of life | 2026-08-10 | `vers:semver/>=8.4.0\|<8.5.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis 7.0 is end-of-life](../rules/database.redis.end-of-life-7.0.html) | End of life | 2024-07-29 | `vers:semver/>=7.0.0\|<7.1.0` | [Redis Open Source version management](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/), [endoflife.date: Redis](https://endoflife.date/redis) |
| [Redis 6.0 is end-of-life](../rules/database.redis.end-of-life-6.0.html) | End of life | 2022-05-31 | `vers:semver/>=6.0.0\|<6.1.0` | [Redis support policy (vendor)](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/), [endoflife.date (index; the vendor page above is the evidence)](https://endoflife.date/redis), [Redis 7.0 release notes](https://raw.githubusercontent.com/redis/redis/7.0/00-RELEASENOTES) |
| [Redis 5.0 is end-of-life](../rules/database.redis.end-of-life-5.0.html) | End of life | 2022-04-27 | `vers:semver/>=5.0.0\|<5.1.0` | [Redis support policy (vendor)](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/), [endoflife.date (index; the vendor page above is the evidence)](https://endoflife.date/redis), [Redis 7.0 release notes](https://raw.githubusercontent.com/redis/redis/7.0/00-RELEASENOTES) |
| [Redis 8.2 reaches end of life on 2030-09-01](../rules/database.redis.end-of-life-8.2.html) | Scheduled end of life | 2030-09-01 | `vers:semver/>=8.2.0\|<8.3.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis 7.2 reaches end of life on 2029-12-01](../rules/database.redis.end-of-life-7.2.html) | Scheduled end of life | 2029-12-01 | `vers:semver/>=7.2.0\|<7.3.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis 7.4 reaches end of life on 2029-12-01](../rules/database.redis.end-of-life-7.4.html) | Scheduled end of life | 2029-12-01 | `vers:semver/>=7.4.0\|<7.5.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis 6.2 reaches end of life on 2027-04-01](../rules/database.redis.end-of-life-6.2.html) | Scheduled end of life | 2027-04-01 | `vers:semver/>=6.2.0\|<6.3.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis 8.8 reaches end of life on 2027-01-29](../rules/database.redis.end-of-life-8.8.html) | Scheduled end of life | 2027-01-29 | `vers:semver/>=8.8.0\|<8.9.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/redis.html#faq",
  "url": "https://velella.sh/offing/eol/redis.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Redis end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Redis releases are end of life. Redis 8.0 is end-of-life as of 2026-12-01. This page lists 11 reviewed lifecycle rules for pkg:generic/redis, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Redis?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:generic/redis."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Redis dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
