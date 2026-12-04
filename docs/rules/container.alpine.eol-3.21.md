---
title: "Alpine Linux image release line 3.21 is end-of-life — dates, impact, migration"
description: "Alpine Linux 3.21 no longer receives security updates; its release branch ended on 2026-11-01."
layout: doc
permalink: "/rules/container.alpine.eol-3.21.html"
canonical_url: "https://velella.sh/offing/rules/container.alpine.eol-3.21.html"
image: "/assets/og/container.alpine.eol-3.21.svg"
review_date: "2026-11-28"
last_modified_at: "2026-11-28"
json_twin: "/rules/container.alpine.eol-3.21.json"
---

# Alpine Linux image release line 3.21 is end-of-life

**End of life** as of 2026-11-01. Replacement: An alpine image on a later supported release line. Source: [Alpine Linux releases](https://alpinelinux.org/releases/).

Check a version:

```bash
offing check pkg:docker/library/alpine
```

Alpine Linux 3.21 no longer receives security updates; its release branch ended on 2026-11-01.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/alpine` |
| Affected versions | `vers:semver/>=3.21.0\|<3.22.0` |
| Date from the source | 2026-11-01 |
| Replacement | An alpine image on a later supported release line |
| Evidence last seen | 2026-11-07 |
| Reviewed | 2026-11-28 by codex-agent |
| Review due | 2027-11-28 (365 days after the last review) |
| Rule ID | `container.alpine.eol-3.21` |

## Sources

- [Alpine Linux releases](https://alpinelinux.org/releases/) (accessed 2026-11-28)
- [Docker Official Image tags for alpine](https://github.com/docker-library/official-images/blob/master/library/alpine) (accessed 2026-11-28)

## Migration

**Constraints**

- Keep the base image and deployment manifests that use alpine on one supported Alpine release line.
- Confirm the application and its dependencies work on the target Alpine release.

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

- [Alpine Linux image release lines 3.20 and older are end-of-life](container.alpine.eol-3.20-and-older.html)

### Same ecosystem

- [Caddy image release lines 1 and older are end-of-life](container.caddy.eol-1-and-older.html)
- [ClickHouse image release lines 26.2 and older are end-of-life](container.clickhouse.eol-26.2-and-older.html)
- [Couchbase Server image release lines 7.2 and older are end-of-life](container.couchbase.eol-7.2-and-older.html)
- [Apache CouchDB image release lines 3.3 and older are end-of-life](container.couchdb.eol-3.3-and-older.html)
- [Debian image release lines 11 and older are end-of-life](container.debian.eol-11-and-older.html)
- [Debian 12 image long-term support ends on June 30, 2028](container.debian.eol-12.html)
- [Debian image release line 10 Extended Long Term Support ends on 2029-06-30](container.debian.extended-support-10.html)
- [Debian image release line 11 Extended Long Term Support ends on 2031-06-30](container.debian.extended-support-11.html)


## Data

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.alpine.eol-3.21`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.alpine.eol-3.21.html",
      "url": "https://velella.sh/offing/rules/container.alpine.eol-3.21.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.alpine.eol-3.21.html",
      "headline": "Alpine Linux image release line 3.21 is end-of-life — dates, impact, migration",
      "description": "Alpine Linux 3.21 no longer receives security updates; its release branch ended on 2026-11-01.",
      "inLanguage": "en",
      "dateModified": "2026-11-28",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Alpine Linux image release line 3.21 is end-of-life",
        "identifier": "pkg:docker/library/alpine"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Alpine Linux releases",
          "url": "https://alpinelinux.org/releases/"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Image tags for alpine",
          "url": "https://github.com/docker-library/official-images/blob/master/library/alpine"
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
      "@id": "https://velella.sh/offing/rules/container.alpine.eol-3.21.html#faq",
      "url": "https://velella.sh/offing/rules/container.alpine.eol-3.21.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/alpine?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2026-11-01. Affected versions: vers:semver/>=3.21.0|\u003c3.22.0. Source: Alpine Linux releases (https://alpinelinux.org/releases/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:docker/library/alpine?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "An alpine image on a later supported release line"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/alpine?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/alpine."
          }
        }
      ]
    }
  ]
}
</script>
