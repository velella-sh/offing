---
title: "Redis image release lines 6.0 and older are end-of-life — dates, impact, migration"
description: "These Redis release lines no longer receive fixes from the vendor."
layout: doc
permalink: "/rules/container.redis.eol-6.0-and-older.html"
canonical_url: "https://velella.sh/offing/rules/container.redis.eol-6.0-and-older.html"
image: "/assets/og/container.redis.eol-6.0-and-older.svg"
review_date: "2026-11-28"
last_modified_at: "2026-11-28"
json_twin: "/rules/container.redis.eol-6.0-and-older.json"
---

# Redis image release lines 6.0 and older are end-of-life

**End of life** as of 2022-05-31. Replacement: A redis image on a supported release line. Source: [Redis release policy (vendor)](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/).

Check a version:

```bash
offing check pkg:docker/library/redis
```

These Redis release lines no longer receive fixes from the vendor.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/redis` |
| Affected versions | `vers:semver/<6.2.0` |
| Date from the source | 2022-05-31 |
| Replacement | A redis image on a supported release line |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-11-28 by codex-agent, drafted by the `endoflife-date` importer |
| Review due | 2027-11-28 (365 days after the last review) |
| Rule ID | `container.redis.eol-6.0-and-older` |

## Sources

- [Redis release policy (vendor)](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) (accessed 2026-11-28)
- [Docker Official Image tags for redis](https://github.com/docker-library/official-images/blob/master/library/redis) (accessed 2026-11-28)

## Migration

**Constraints**

- Keep the base image, Compose image, CI service containers, and deployment manifests that use redis on one supported Redis release line.
- Confirm the application and its data or configuration work on the target Redis release; read the vendor's upgrade notes before moving across several release lines.

**Steps**

1. **Update the base image.** Change the reported FROM line or Compose image to a tag on a supported release line, and pin it to a digest if your policy requires.
2. **Align other image references.** Update other Dockerfiles, Compose files, CI service containers, and deployment manifests that use the same image so they agree.

**Verification**

- `docker build .`: Build the image on the new base.
- `docker run --rm IMAGE sh -c 'echo ok'`: Confirm the container starts on the new base.

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Redis image release line 6.2 reaches end-of-life on 2027-04-01](container.redis.eol-6.2-and-older.html)
- [Redis image release line 7.2 reaches end of life on 2029-12-01](container.redis.eol-7.2.html)
- [Redis image release line 7.4 reaches end of life on 2029-12-01](container.redis.eol-7.4.html)
- [Redis image release line 8.0 is end-of-life](container.redis.eol-8.0.html)
- [Redis image release line 8.2 reaches end of life on 2030-09-01](container.redis.eol-8.2.html)
- [Redis image release line 8.4 is end-of-life](container.redis.eol-8.4.html)
- [Redis image release line 8.6 is end-of-life](container.redis.eol-8.6.html)
- [Redis image release line 8.8 reaches end of life on 2027-01-29](container.redis.eol-8.8.html)

### Same ecosystem

- [Alpine Linux image release lines 3.20 and older are end-of-life](container.alpine.eol-3.20-and-older.html)
- [Alpine Linux image release line 3.21 is end-of-life](container.alpine.eol-3.21.html)
- [Caddy image release lines 1 and older are end-of-life](container.caddy.eol-1-and-older.html)
- [ClickHouse image release lines 26.2 and older are end-of-life](container.clickhouse.eol-26.2-and-older.html)
- [Couchbase Server image release lines 7.2 and older are end-of-life](container.couchbase.eol-7.2-and-older.html)
- [Apache CouchDB image release lines 3.3 and older are end-of-life](container.couchdb.eol-3.3-and-older.html)
- [Debian image release lines 11 and older are end-of-life](container.debian.eol-11-and-older.html)
- [Debian 12 image long-term support ends on June 30, 2028](container.debian.eol-12.html)


## Data

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.redis.eol-6.0-and-older`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.redis.eol-6.0-and-older.html",
      "url": "https://velella.sh/offing/rules/container.redis.eol-6.0-and-older.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.redis.eol-6.0-and-older.html",
      "headline": "Redis image release lines 6.0 and older are end-of-life — dates, impact, migration",
      "description": "These Redis release lines no longer receive fixes from the vendor.",
      "inLanguage": "en",
      "dateModified": "2026-11-28",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Redis image release lines 6.0 and older are end-of-life",
        "identifier": "pkg:docker/library/redis"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Redis release policy (vendor)",
          "url": "https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Image tags for redis",
          "url": "https://github.com/docker-library/official-images/blob/master/library/redis"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/container.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/container.redis.eol-6.0-and-older.html#faq",
      "url": "https://velella.sh/offing/rules/container.redis.eol-6.0-and-older.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/redis?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2022-05-31. Affected versions: vers:semver/\u003c6.2.0. Source: Redis release policy (vendor) (https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:docker/library/redis?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A redis image on a supported release line"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/redis?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/redis."
          }
        }
      ]
    }
  ]
}
</script>
