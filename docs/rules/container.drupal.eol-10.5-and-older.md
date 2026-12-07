---
title: "Drupal image release lines 10.5 and older are end-of-life — dates, impact, migration"
description: "These Drupal release lines no longer receive security fixes from the vendor: the core release schedule ends security support for 10.5 when 11.4 is released, in the week of 2026-06-29, and lists 10.6…"
layout: doc
permalink: "/rules/container.drupal.eol-10.5-and-older.html"
canonical_url: "https://velella.sh/offing/rules/container.drupal.eol-10.5-and-older.html"
image: "/assets/og/container.drupal.eol-10.5-and-older.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.drupal.eol-10.5-and-older.json"
---

# Drupal image release lines 10.5 and older are end-of-life

**End of life** as of 2026-07-01. Replacement: A drupal image on a supported release line. Source: [Drupal release policy (vendor)](https://www.drupal.org/about/core/policies/core-release-cycles/schedule).

Check a version:

```bash
offing check pkg:docker/library/drupal
```

These Drupal release lines no longer receive security fixes from the vendor: the core release schedule ends security support for 10.5 when 11.4 is released, in the week of 2026-06-29, and lists 10.6 as the only supported minor of Drupal 10.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/drupal` |
| Affected versions | `vers:semver/<10.6.0` |
| Date from the source | 2026-07-01 |
| Replacement | A drupal image on a supported release line |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `endoflife-date` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.drupal.eol-10.5-and-older` |

## Sources

- [Drupal release policy (vendor)](https://www.drupal.org/about/core/policies/core-release-cycles/schedule) (accessed 2026-12-05)
- [Docker Official Image tags for drupal](https://github.com/docker-library/official-images/blob/master/library/drupal) (accessed 2026-11-28)
- [Drupal core 11.4.0 release record](https://www.drupal.org/project/drupal/releases/11.4.0) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep the base image, Compose image, CI service containers, and deployment manifests that use drupal on one supported Drupal release line.
- Confirm the application and its data or configuration work on the target Drupal release; read the vendor's upgrade notes before moving across several release lines.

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.drupal.eol-10.5-and-older`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.drupal.eol-10.5-and-older.html",
      "url": "https://velella.sh/offing/rules/container.drupal.eol-10.5-and-older.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.drupal.eol-10.5-and-older.html",
      "headline": "Drupal image release lines 10.5 and older are end-of-life — dates, impact, migration",
      "description": "These Drupal release lines no longer receive security fixes from the vendor: the core release schedule ends security support for 10.5 when 11.4 is released, in the week of 2026-06-29, and lists 10.6…",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Drupal image release lines 10.5 and older are end-of-life",
        "identifier": "pkg:docker/library/drupal"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Drupal release policy (vendor)",
          "url": "https://www.drupal.org/about/core/policies/core-release-cycles/schedule"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Image tags for drupal",
          "url": "https://github.com/docker-library/official-images/blob/master/library/drupal"
        },
        {
          "@type": "CreativeWork",
          "name": "Drupal core 11.4.0 release record",
          "url": "https://www.drupal.org/project/drupal/releases/11.4.0"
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
      "@id": "https://velella.sh/offing/rules/container.drupal.eol-10.5-and-older.html#faq",
      "url": "https://velella.sh/offing/rules/container.drupal.eol-10.5-and-older.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/drupal?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2026-07-01. Affected versions: vers:semver/\u003c10.6.0. Source: Drupal release policy (vendor) (https://www.drupal.org/about/core/policies/core-release-cycles/schedule)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:docker/library/drupal?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A drupal image on a supported release line"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/drupal?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/drupal."
          }
        }
      ]
    }
  ]
}
</script>
