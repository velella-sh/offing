---
title: "Python image release line 3.11 reaches end-of-life on 2027-10-31 — dates, impact, migration"
description: "Python 3.11 is scheduled to stop receiving security fixes from the Python core team on 2027-10-31, so images tagged with it will then be built on an unsupported runtime."
layout: doc
permalink: "/rules/container.python.eol-3.11-and-older.html"
canonical_url: "https://velella.sh/offing/rules/container.python.eol-3.11-and-older.html"
image: "/assets/og/container.python.eol-3.11-and-older.svg"
review_date: "2026-11-28"
last_modified_at: "2026-11-28"
json_twin: "/rules/container.python.eol-3.11-and-older.json"
---

# Python image release line 3.11 reaches end-of-life on 2027-10-31

**Scheduled end of life** as of 2027-10-31. Replacement: A python image on a later supported release line. Source: [Status of Python versions](https://devguide.python.org/versions/).

Check a version:

```bash
offing check pkg:docker/library/python
```

Python 3.11 is scheduled to stop receiving security fixes from the Python core team on 2027-10-31, so images tagged with it will then be built on an unsupported runtime.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:docker/library/python` |
| Affected versions | `vers:semver/>=3.11.0\|<3.12.0` |
| Date from the source | 2027-10-31 |
| Replacement | A python image on a later supported release line |
| Evidence last seen | 2026-11-03 |
| Reviewed | 2026-11-28 by codex-agent, drafted by the `container-official-images` importer |
| Review due | 2027-11-28 (365 days after the last review) |
| Rule ID | `container.python.eol-3.11-and-older` |

## Sources

- [Status of Python versions](https://devguide.python.org/versions/) (accessed 2026-11-28)
- [Python release cycle (machine-readable)](https://peps.python.org/api/release-cycle.json) (accessed 2026-11-28)
- [Docker Official Image tags for python](https://github.com/docker-library/official-images/blob/master/library/python) (accessed 2026-11-28)

## Migration

**Constraints**

- Keep the base image, requires-python, CI matrices, and deployment runtimes on one supported Python release.
- Confirm binary wheels and dependencies support the target Python release; rebuild any virtual environment or wheel cache inside the image.

**Steps**

1. **Update the base image.** Change the reported FROM line or Compose image to a tag on a supported release line, and pin it to a digest if your policy requires.
2. **Align other image references.** Update other Dockerfiles, Compose files, CI service containers, and deployment manifests that use the same image so they agree.

**Verification**

- `docker build .`: Build the image on the new base.
- `docker run --rm IMAGE python --version`: Confirm the container runs the intended Python version.

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Python image release lines 3.10 and older are end-of-life](container.python.eol-3.10-and-older.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.python.eol-3.11-and-older`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.python.eol-3.11-and-older.html",
      "url": "https://velella.sh/offing/rules/container.python.eol-3.11-and-older.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.python.eol-3.11-and-older.html",
      "headline": "Python image release line 3.11 reaches end-of-life on 2027-10-31 — dates, impact, migration",
      "description": "Python 3.11 is scheduled to stop receiving security fixes from the Python core team on 2027-10-31, so images tagged with it will then be built on an unsupported runtime.",
      "inLanguage": "en",
      "dateModified": "2026-11-28",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Python image release line 3.11 reaches end-of-life on 2027-10-31",
        "identifier": "pkg:docker/library/python"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Status of Python versions",
          "url": "https://devguide.python.org/versions/"
        },
        {
          "@type": "CreativeWork",
          "name": "Python release cycle (machine-readable)",
          "url": "https://peps.python.org/api/release-cycle.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Image tags for python",
          "url": "https://github.com/docker-library/official-images/blob/master/library/python"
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
      "@id": "https://velella.sh/offing/rules/container.python.eol-3.11-and-older.html#faq",
      "url": "https://velella.sh/offing/rules/container.python.eol-3.11-and-older.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/python?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-10-31. Affected versions: vers:semver/>=3.11.0|\u003c3.12.0. Source: Status of Python versions (https://devguide.python.org/versions/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:docker/library/python?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A python image on a later supported release line"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/python?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/python."
          }
        }
      ]
    }
  ]
}
</script>
