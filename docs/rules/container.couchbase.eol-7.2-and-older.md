---
title: "Couchbase Server image release lines 7.2 and older are end-of-life — dates, impact, migration"
description: "These Couchbase Server release lines are past their end-of-life date in the vendor's lifecycle schedule (7.2 reached end of life in July 2026; 7.6 is supported until March 2027)."
layout: doc
permalink: "/rules/container.couchbase.eol-7.2-and-older.html"
canonical_url: "https://velella.sh/offing/rules/container.couchbase.eol-7.2-and-older.html"
image: "/assets/og/container.couchbase.eol-7.2-and-older.svg"
review_date: "2026-11-28"
last_modified_at: "2026-11-28"
json_twin: "/rules/container.couchbase.eol-7.2-and-older.json"
---

# Couchbase Server image release lines 7.2 and older are end-of-life

**End of life** as of 2026-07-31. Replacement: A couchbase image on a supported release line. Source: [Couchbase software lifecycle schedules](https://www.couchbase.com/support-policy/EOL/).

Check a version:

```bash
offing check pkg:docker/library/couchbase
```

These Couchbase Server release lines are past their end-of-life date in the vendor's lifecycle schedule (7.2 reached end of life in July 2026; 7.6 is supported until March 2027).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/couchbase` |
| Affected versions | `vers:semver/<7.6.0` |
| Date from the source | 2026-07-31 |
| Replacement | A couchbase image on a supported release line |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-11-28 by codex-agent, drafted by the `endoflife-date` importer |
| Review due | 2027-11-28 (365 days after the last review) |
| Rule ID | `container.couchbase.eol-7.2-and-older` |

## Sources

- [Couchbase software lifecycle schedules](https://www.couchbase.com/support-policy/EOL/) (accessed 2026-11-28)
- [Couchbase enterprise software support policy](https://www.couchbase.com/support-policy/enterprise-software/) (accessed 2026-11-28)
- [Docker Official Image tags for couchbase](https://github.com/docker-library/official-images/blob/master/library/couchbase) (accessed 2026-11-28)

## Migration

**Constraints**

- Keep the base image, Compose image, CI service containers, and deployment manifests that use couchbase on one supported Couchbase Server release line.
- Confirm the application and its data or configuration work on the target Couchbase Server release; read the vendor's upgrade notes before moving across several release lines.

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
- [Apache CouchDB image release lines 3.3 and older are end-of-life](container.couchdb.eol-3.3-and-older.html)
- [Debian image release lines 11 and older are end-of-life](container.debian.eol-11-and-older.html)
- [Debian 12 image long-term support ends on June 30, 2028](container.debian.eol-12.html)
- [Debian image release line 10 Extended Long Term Support ends on 2029-06-30](container.debian.extended-support-10.html)


## Data

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.couchbase.eol-7.2-and-older`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.couchbase.eol-7.2-and-older.html",
      "url": "https://velella.sh/offing/rules/container.couchbase.eol-7.2-and-older.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.couchbase.eol-7.2-and-older.html",
      "headline": "Couchbase Server image release lines 7.2 and older are end-of-life — dates, impact, migration",
      "description": "These Couchbase Server release lines are past their end-of-life date in the vendor's lifecycle schedule (7.2 reached end of life in July 2026; 7.6 is supported until March 2027).",
      "inLanguage": "en",
      "dateModified": "2026-11-28",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Couchbase Server image release lines 7.2 and older are end-of-life",
        "identifier": "pkg:docker/library/couchbase"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Couchbase software lifecycle schedules",
          "url": "https://www.couchbase.com/support-policy/EOL/"
        },
        {
          "@type": "CreativeWork",
          "name": "Couchbase enterprise software support policy",
          "url": "https://www.couchbase.com/support-policy/enterprise-software/"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Image tags for couchbase",
          "url": "https://github.com/docker-library/official-images/blob/master/library/couchbase"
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
      "@id": "https://velella.sh/offing/rules/container.couchbase.eol-7.2-and-older.html#faq",
      "url": "https://velella.sh/offing/rules/container.couchbase.eol-7.2-and-older.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/couchbase?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2026-07-31. Affected versions: vers:semver/\u003c7.6.0. Source: Couchbase software lifecycle schedules (https://www.couchbase.com/support-policy/EOL/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:docker/library/couchbase?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A couchbase image on a supported release line"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/couchbase?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/couchbase."
          }
        }
      ]
    }
  ]
}
</script>
