---
title: "Traefik image release lines 3.6 and older are end-of-life — dates, impact, migration"
description: "Traefik 3.6 ended security support on 2026-08-16 and 2.11 on 2026-09-07. The vendor publishes dates for the end of active support on 3.0 through 3.5, which had no separate security phase."
layout: doc
permalink: "/rules/container.traefik.eol-3.6-and-older.html"
canonical_url: "https://velella.sh/offing/rules/container.traefik.eol-3.6-and-older.html"
image: "/assets/og/container.traefik.eol-3.6-and-older.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.traefik.eol-3.6-and-older.json"
---

# Traefik image release lines 3.6 and older are end-of-life

**End of life** as of 2026-09-07. Replacement: A traefik image on a supported release line. Source: [Traefik Proxy release policy and maintenance status](https://doc.traefik.io/traefik/deprecation/releases/).

Check a version:

```bash
offing check pkg:docker/library/traefik
```

Traefik 3.6 ended security support on 2026-08-16 and 2.11 on 2026-09-07. The vendor publishes dates for the end of active support on 3.0 through 3.5, which had no separate security phase.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/traefik` |
| Affected versions | `vers:semver/<3.7.0` |
| Date from the source | 2026-09-07 |
| Replacement | A traefik image on a supported release line |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `endoflife-date` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.traefik.eol-3.6-and-older` |

## Sources

- [Traefik Proxy release policy and maintenance status](https://doc.traefik.io/traefik/deprecation/releases/) (accessed 2026-12-05)
- [Docker Official Image tags for traefik](https://github.com/docker-library/official-images/blob/master/library/traefik) (accessed 2026-11-28)

## Migration

**Constraints**

- Keep the base image, Compose image, CI service containers, and deployment manifests that use traefik on one supported Traefik release line.
- Confirm the application and its data or configuration work on the target Traefik release; read the vendor's upgrade notes before moving across several release lines.

**Steps**

1. **Update the base image.** Change the reported FROM line or Compose image to a tag on a supported release line, and pin it to a digest if your policy requires.
2. **Align other image references.** Update other Dockerfiles, Compose files, CI service containers, and deployment manifests that use the same image so they agree.

**Verification**

- `docker build .`: Build the image on the new base.
- `docker run --rm IMAGE sh -c 'echo ok'`: Confirm the container starts on the new base.

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.traefik.eol-3.6-and-older`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.traefik.eol-3.6-and-older.html",
      "url": "https://velella.sh/offing/rules/container.traefik.eol-3.6-and-older.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.traefik.eol-3.6-and-older.html",
      "headline": "Traefik image release lines 3.6 and older are end-of-life — dates, impact, migration",
      "description": "Traefik 3.6 ended security support on 2026-08-16 and 2.11 on 2026-09-07. The vendor publishes dates for the end of active support on 3.0 through 3.5, which had no separate security phase.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Traefik image release lines 3.6 and older are end-of-life",
        "identifier": "pkg:docker/library/traefik"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Traefik Proxy release policy and maintenance status",
          "url": "https://doc.traefik.io/traefik/deprecation/releases/"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Image tags for traefik",
          "url": "https://github.com/docker-library/official-images/blob/master/library/traefik"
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
      "@id": "https://velella.sh/offing/rules/container.traefik.eol-3.6-and-older.html#faq",
      "url": "https://velella.sh/offing/rules/container.traefik.eol-3.6-and-older.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/traefik?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2026-09-07. Affected versions: vers:semver/\u003c3.7.0. Source: Traefik Proxy release policy and maintenance status (https://doc.traefik.io/traefik/deprecation/releases/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:docker/library/traefik?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A traefik image on a supported release line"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/traefik?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/traefik."
          }
        }
      ]
    }
  ]
}
</script>
