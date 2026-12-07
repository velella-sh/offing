---
title: "Is Redis Docker image end of life? — versions, dates, sources"
description: "Some Redis Docker image releases are end of life. Redis image release line 8.0 is end-of-life as of 2026-12-01."
permalink: "/eol/docker-redis.html"
canonical_url: "https://velella.sh/offing/eol/docker-redis.html"
---

# Is Redis Docker image end of life?

**Some Redis Docker image releases are end of life.** Redis image release line 8.0 is end-of-life as of 2026-12-01. This page lists 9 reviewed lifecycle rules for `pkg:docker/library/redis`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:docker/library/redis
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Redis image release line 8.0 is end-of-life](../rules/container.redis.eol-8.0.html) | End of life | 2026-12-01 | `vers:semver/>=8.0.0\|<8.1.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis image release line 8.6 is end-of-life](../rules/container.redis.eol-8.6.html) | End of life | 2026-11-25 | `vers:semver/>=8.6.0\|<8.7.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis image release line 8.4 is end-of-life](../rules/container.redis.eol-8.4.html) | End of life | 2026-08-10 | `vers:semver/>=8.4.0\|<8.5.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis image release lines 6.0 and older are end-of-life](../rules/container.redis.eol-6.0-and-older.html) | End of life | 2022-05-31 | `vers:semver/<6.2.0` | [Redis release policy (vendor)](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/), [Docker Official Image tags for redis](https://github.com/docker-library/official-images/blob/master/library/redis) |
| [Redis image release line 8.2 reaches end of life on 2030-09-01](../rules/container.redis.eol-8.2.html) | Scheduled end of life | 2030-09-01 | `vers:semver/>=8.2.0\|<8.3.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis image release line 7.2 reaches end of life on 2029-12-01](../rules/container.redis.eol-7.2.html) | Scheduled end of life | 2029-12-01 | `vers:semver/>=7.2.0\|<7.3.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis image release line 7.4 reaches end of life on 2029-12-01](../rules/container.redis.eol-7.4.html) | Scheduled end of life | 2029-12-01 | `vers:semver/>=7.4.0\|<7.5.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |
| [Redis image release line 6.2 reaches end-of-life on 2027-04-01](../rules/container.redis.eol-6.2-and-older.html) | Scheduled end of life | 2027-04-01 | `vers:semver/>=6.2.0\|<6.3.0` | [Redis release policy (vendor)](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/), [Docker Official Image tags for redis](https://github.com/docker-library/official-images/blob/master/library/redis) |
| [Redis image release line 8.8 reaches end of life on 2027-01-29](../rules/container.redis.eol-8.8.html) | Scheduled end of life | 2027-01-29 | `vers:semver/>=8.8.0\|<8.9.0` | [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/docker-redis.html#faq",
  "url": "https://velella.sh/offing/eol/docker-redis.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Redis Docker image end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Redis Docker image releases are end of life. Redis image release line 8.0 is end-of-life as of 2026-12-01. This page lists 9 reviewed lifecycle rules for pkg:docker/library/redis, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Redis Docker image?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:docker/library/redis."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Redis Docker image dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
