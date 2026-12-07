---
title: "The Dockerfile legacy \"ENV key value\" form is deprecated — dates, impact, migration"
description: "Docker's LegacyKeyValueFormat build check flags the space-separated ENV form and recommends writing each assignment as key=value."
layout: doc
permalink: "/rules/container.dockerfile.legacy-env-format.html"
canonical_url: "https://velella.sh/offing/rules/container.dockerfile.legacy-env-format.html"
image: "/assets/og/container.dockerfile.legacy-env-format.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/container.dockerfile.legacy-env-format.json"
---

# The Dockerfile legacy "ENV key value" form is deprecated

**Deprecated** as of 2020-12-08. Replacement: The ENV key=value form, with the value quoted when it contains spaces. Source: [Docker build check: LegacyKeyValueFormat](https://docs.docker.com/reference/build-checks/legacy-key-value-format/).

Check a version:

```bash
offing check pkg:generic/dockerfile
```

Docker's LegacyKeyValueFormat build check flags the space-separated ENV form and recommends writing each assignment as key=value.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:generic/dockerfile` |
| Affected versions | `vers:semver/*` |
| Date from the source | 2020-12-08 |
| Replacement | The ENV key=value form, with the value quoted when it contains spaces |
| Evidence last seen | 2026-10-31 |
| Reviewed | 2026-12-06 by codex-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `container.dockerfile.legacy-env-format` |

## Sources

- [Docker build check: LegacyKeyValueFormat](https://docs.docker.com/reference/build-checks/legacy-key-value-format/) (accessed 2026-12-06)
- [Dockerfile reference: ENV](https://docs.docker.com/reference/dockerfile/#env) (accessed 2026-10-31)
- [Docker notice for legacy ENV](https://docs.docker.com/engine/deprecated/#dockerfile-legacy-env-name-value-syntax) (accessed 2026-12-05)
- [Docker Engine 20.10.0 release notes](https://docs.docker.com/engine/release-notes/20.10/#20100) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep the variable name and its value unchanged.
- Use one key=value assignment per variable.

**Steps**

1. **Write the variable as key=value.** Replace ENV key value with ENV key="value", quoting the value when it contains spaces.

**Verification**

- `docker build .`: Build the image with the rewritten Dockerfile.
- `docker run --rm IMAGE env`: Confirm the variable keeps its name and value.

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [The Dockerfile MAINTAINER instruction is deprecated](container.dockerfile.maintainer.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.dockerfile.legacy-env-format`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.dockerfile.legacy-env-format.html",
      "url": "https://velella.sh/offing/rules/container.dockerfile.legacy-env-format.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.dockerfile.legacy-env-format.html",
      "headline": "The Dockerfile legacy \"ENV key value\" form is deprecated — dates, impact, migration",
      "description": "Docker's LegacyKeyValueFormat build check flags the space-separated ENV form and recommends writing each assignment as key=value.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "The Dockerfile legacy \"ENV key value\" form is deprecated",
        "identifier": "pkg:generic/dockerfile"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Docker build check: LegacyKeyValueFormat",
          "url": "https://docs.docker.com/reference/build-checks/legacy-key-value-format/"
        },
        {
          "@type": "CreativeWork",
          "name": "Dockerfile reference: ENV",
          "url": "https://docs.docker.com/reference/dockerfile/#env"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker notice for legacy ENV",
          "url": "https://docs.docker.com/engine/deprecated/#dockerfile-legacy-env-name-value-syntax"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Engine 20.10.0 release notes",
          "url": "https://docs.docker.com/engine/release-notes/20.10/#20100"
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
      "@id": "https://velella.sh/offing/rules/container.dockerfile.legacy-env-format.html#faq",
      "url": "https://velella.sh/offing/rules/container.dockerfile.legacy-env-format.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/dockerfile?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2020-12-08. Affected versions: vers:semver/*. Source: Docker build check: LegacyKeyValueFormat (https://docs.docker.com/reference/build-checks/legacy-key-value-format/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/dockerfile?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "The ENV key=value form, with the value quoted when it contains spaces"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/dockerfile?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/dockerfile."
          }
        }
      ]
    }
  ]
}
</script>
