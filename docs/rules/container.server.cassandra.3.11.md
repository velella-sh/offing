---
title: "cassandra official image: Apache Cassandra 3.11 end of life — dates, impact, migration"
description: "Apache Cassandra 5.0 release and 3.x end of life publishes 2024-09-05 for the end of life of Apache Cassandra 3.11. The Docker Official Images definition ties these tags to that release line."
layout: doc
permalink: "/rules/container.server.cassandra.3.11.html"
canonical_url: "https://velella.sh/offing/rules/container.server.cassandra.3.11.html"
image: "/assets/og/container.server.cassandra.3.11.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.server.cassandra.3.11.json"
---

# cassandra official image: Apache Cassandra 3.11 end of life

**End of life** as of 2024-09-05. Source: [Apache Cassandra 5.0 release and 3.x end of life](https://cassandra.apache.org/_/blog/Apache-Cassandra-5.0-Announcement.html).

Check a version:

```bash
offing check pkg:docker/library/cassandra
```

Apache Cassandra 5.0 release and 3.x end of life publishes 2024-09-05 for the end of life of Apache Cassandra 3.11. The Docker Official Images definition ties these tags to that release line.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/cassandra` |
| Affected versions | `vers:semver/3.11-jammy\|3.11\|3.11.17-jammy\|3.11.17` |
| Date from the source | 2024-09-05 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-container` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.server.cassandra.3.11` |

## Sources

- [Apache Cassandra 5.0 release and 3.x end of life](https://cassandra.apache.org/_/blog/Apache-Cassandra-5.0-Announcement.html) (accessed 2026-12-20)
- [Docker Official Images library/cassandra](https://raw.githubusercontent.com/docker-library/official-images/fdb271abbc24f294ba7c0261bbce9913f8308e36/library/cassandra) (accessed 2026-12-20)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [cassandra official image: Apache Cassandra 3.0 end of life](container.server.cassandra.3.0.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.server.cassandra.3.11`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.server.cassandra.3.11.html",
      "url": "https://velella.sh/offing/rules/container.server.cassandra.3.11.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.server.cassandra.3.11.html",
      "headline": "cassandra official image: Apache Cassandra 3.11 end of life — dates, impact, migration",
      "description": "Apache Cassandra 5.0 release and 3.x end of life publishes 2024-09-05 for the end of life of Apache Cassandra 3.11. The Docker Official Images definition ties these tags to that release line.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "cassandra official image: Apache Cassandra 3.11 end of life",
        "identifier": "pkg:docker/library/cassandra"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Apache Cassandra 5.0 release and 3.x end of life",
          "url": "https://cassandra.apache.org/_/blog/Apache-Cassandra-5.0-Announcement.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Images library/cassandra",
          "url": "https://raw.githubusercontent.com/docker-library/official-images/fdb271abbc24f294ba7c0261bbce9913f8308e36/library/cassandra"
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
      "@id": "https://velella.sh/offing/rules/container.server.cassandra.3.11.html#faq",
      "url": "https://velella.sh/offing/rules/container.server.cassandra.3.11.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/cassandra?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2024-09-05. Affected versions: vers:semver/3.11-jammy|3.11|3.11.17-jammy|3.11.17. Source: Apache Cassandra 5.0 release and 3.x end of life (https://cassandra.apache.org/_/blog/Apache-Cassandra-5.0-Announcement.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/cassandra?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/cassandra."
          }
        }
      ]
    }
  ]
}
</script>
