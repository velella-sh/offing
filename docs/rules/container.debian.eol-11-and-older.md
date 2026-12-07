---
title: "Debian image release lines 11 and older are end-of-life — dates, impact, migration"
description: "These Debian releases no longer receive LTS security updates from the vendor."
layout: doc
permalink: "/rules/container.debian.eol-11-and-older.html"
canonical_url: "https://velella.sh/offing/rules/container.debian.eol-11-and-older.html"
image: "/assets/og/container.debian.eol-11-and-older.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.debian.eol-11-and-older.json"
---

# Debian image release lines 11 and older are end-of-life

**End of life** as of 2026-08-31. Replacement: A debian image on a supported release line. Source: [Debian LTS](https://wiki.debian.org/LTS).

Check a version:

```bash
offing check pkg:docker/library/debian
```

These Debian releases no longer receive LTS security updates from the vendor.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/debian` |
| Affected versions | `vers:semver/<12.0.0` |
| Date from the source | 2026-08-31 |
| Replacement | A debian image on a supported release line |
| Evidence last seen | 2026-10-26 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.debian.eol-11-and-older` |

## Sources

- [Debian LTS](https://wiki.debian.org/LTS) (accessed 2026-12-05)
- [Debian Releases](https://www.debian.org/releases/) (accessed 2026-12-05)
- [Docker Official Image tags for debian](https://github.com/docker-library/official-images/blob/master/library/debian) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep the base image and deployment manifests that use debian on one supported Debian release line.
- Confirm the application and its dependencies work on the target Debian release.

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

- [Debian 12 image long-term support ends on June 30, 2028](container.debian.eol-12.html)
- [Debian 13 image long-term support ends on 2030-06-30](container.debian.eol-13.html)
- [Debian image release line 10 Extended Long Term Support ends on 2029-06-30](container.debian.extended-support-10.html)
- [Debian image release line 11 Extended Long Term Support ends on 2031-06-30](container.debian.extended-support-11.html)

### Same ecosystem

- [Alpine Linux image release lines 3.20 and older are end-of-life](container.alpine.eol-3.20-and-older.html)
- [Alpine Linux image release line 3.21 is end-of-life](container.alpine.eol-3.21.html)
- [Caddy image release lines 1 and older are end-of-life](container.caddy.eol-1-and-older.html)
- [ClickHouse image release lines 26.2 and older are end-of-life](container.clickhouse.eol-26.2-and-older.html)
- [Couchbase Server image release lines 7.2 and older are end-of-life](container.couchbase.eol-7.2-and-older.html)
- [Apache CouchDB image release lines 3.3 and older are end-of-life](container.couchdb.eol-3.3-and-older.html)
- [The Dockerfile legacy "ENV key value" form is deprecated](container.dockerfile.legacy-env-format.html)
- [The Dockerfile MAINTAINER instruction is deprecated](container.dockerfile.maintainer.html)


## Data

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.debian.eol-11-and-older`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.debian.eol-11-and-older.html",
      "url": "https://velella.sh/offing/rules/container.debian.eol-11-and-older.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.debian.eol-11-and-older.html",
      "headline": "Debian image release lines 11 and older are end-of-life — dates, impact, migration",
      "description": "These Debian releases no longer receive LTS security updates from the vendor.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Debian image release lines 11 and older are end-of-life",
        "identifier": "pkg:docker/library/debian"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Debian LTS",
          "url": "https://wiki.debian.org/LTS"
        },
        {
          "@type": "CreativeWork",
          "name": "Debian Releases",
          "url": "https://www.debian.org/releases/"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Image tags for debian",
          "url": "https://github.com/docker-library/official-images/blob/master/library/debian"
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
      "@id": "https://velella.sh/offing/rules/container.debian.eol-11-and-older.html#faq",
      "url": "https://velella.sh/offing/rules/container.debian.eol-11-and-older.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2026-08-31. Affected versions: vers:semver/\u003c12.0.0. Source: Debian LTS (https://wiki.debian.org/LTS)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:docker/library/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A debian image on a supported release line"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/debian."
          }
        }
      ]
    }
  ]
}
</script>
