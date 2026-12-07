---
title: "Apache CouchDB image release lines 3.3 and older are end-of-life — dates, impact, migration"
description: "The CouchDB project publishes CVE fixes only for the current release series and its immediate predecessor, so these older release lines receive no security fixes by policy."
layout: doc
permalink: "/rules/container.couchdb.eol-3.3-and-older.html"
canonical_url: "https://velella.sh/offing/rules/container.couchdb.eol-3.3-and-older.html"
image: "/assets/og/container.couchdb.eol-3.3-and-older.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/container.couchdb.eol-3.3-and-older.json"
---

# Apache CouchDB image release lines 3.3 and older are end-of-life

**End of life.** The source gives no day. Replacement: A couchdb image on a supported release line. Source: [Apache CouchDB security policy](https://docs.couchdb.org/en/stable/cve/index.html).

Check a version:

```bash
offing check pkg:docker/library/couchdb
```

The CouchDB project publishes CVE fixes only for the current release series and its immediate predecessor, so these older release lines receive no security fixes by policy.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/couchdb` |
| Affected versions | `vers:semver/<3.4.0` |
| Date from the source | The source gives no day |
| Replacement | A couchdb image on a supported release line |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `endoflife-date` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `container.couchdb.eol-3.3-and-older` |

## Sources

- [Apache CouchDB security policy](https://docs.couchdb.org/en/stable/cve/index.html) (accessed 2026-12-06)
- [Apache CouchDB current downloads](https://couchdb.apache.org/) (accessed 2026-11-28)
- [Docker Official Image tags for couchdb](https://github.com/docker-library/official-images/blob/master/library/couchdb) (accessed 2026-11-28)
- [Apache CouchDB 3.5.0 release announcement](https://blog.couchdb.org/2025/05/06/3-5-0/) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep the base image, Compose image, CI service containers, and deployment manifests that use couchdb on one supported CouchDB release line.
- Confirm the application and its data or configuration work on the target CouchDB release; read the vendor's upgrade notes before moving across several release lines.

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
- [Debian image release lines 11 and older are end-of-life](container.debian.eol-11-and-older.html)
- [Debian 12 image long-term support ends on June 30, 2028](container.debian.eol-12.html)
- [Debian 13 image long-term support ends on 2030-06-30](container.debian.eol-13.html)


## Data

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.couchdb.eol-3.3-and-older`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.couchdb.eol-3.3-and-older.html",
      "url": "https://velella.sh/offing/rules/container.couchdb.eol-3.3-and-older.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.couchdb.eol-3.3-and-older.html",
      "headline": "Apache CouchDB image release lines 3.3 and older are end-of-life — dates, impact, migration",
      "description": "The CouchDB project publishes CVE fixes only for the current release series and its immediate predecessor, so these older release lines receive no security fixes by policy.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Apache CouchDB image release lines 3.3 and older are end-of-life",
        "identifier": "pkg:docker/library/couchdb"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Apache CouchDB security policy",
          "url": "https://docs.couchdb.org/en/stable/cve/index.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Apache CouchDB current downloads",
          "url": "https://couchdb.apache.org/"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Image tags for couchdb",
          "url": "https://github.com/docker-library/official-images/blob/master/library/couchdb"
        },
        {
          "@type": "CreativeWork",
          "name": "Apache CouchDB 3.5.0 release announcement",
          "url": "https://blog.couchdb.org/2025/05/06/3-5-0/"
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
      "@id": "https://velella.sh/offing/rules/container.couchdb.eol-3.3-and-older.html#faq",
      "url": "https://velella.sh/offing/rules/container.couchdb.eol-3.3-and-older.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/couchdb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:semver/\u003c3.4.0. Source: Apache CouchDB security policy (https://docs.couchdb.org/en/stable/cve/index.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:docker/library/couchdb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A couchdb image on a supported release line"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/couchdb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/couchdb."
          }
        }
      ]
    }
  ]
}
</script>
