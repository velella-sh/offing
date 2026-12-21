---
title: "elasticsearch official image: Elasticsearch 8 end of the Elastic Support Term — dates, impact, migration"
description: "Elastic Product and Version End of Life Policy publishes 2027-07-15 for the end of the Elastic Support Term of Elasticsearch 8."
layout: doc
permalink: "/rules/container.server.elasticsearch.8.html"
canonical_url: "https://velella.sh/offing/rules/container.server.elasticsearch.8.html"
image: "/assets/og/container.server.elasticsearch.8.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.server.elasticsearch.8.json"
---

# elasticsearch official image: Elasticsearch 8 end of the Elastic Support Term

**Scheduled end of life** as of 2027-07-15. Source: [Elastic Product and Version End of Life Policy](https://www.elastic.co/support/eol).

Check a version:

```bash
offing check pkg:docker/library/elasticsearch
```

Elastic Product and Version End of Life Policy publishes 2027-07-15 for the end of the Elastic Support Term of Elasticsearch 8. The Docker Official Images definition ties these tags to that release line.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:docker/library/elasticsearch` |
| Affected versions | `vers:semver/8.19.26` |
| Date from the source | 2027-07-15 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-container` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.server.elasticsearch.8` |

## Sources

- [Elastic Product and Version End of Life Policy](https://www.elastic.co/support/eol) (accessed 2026-12-20)
- [Docker Official Images library/elasticsearch](https://raw.githubusercontent.com/docker-library/official-images/4487920cec492d70ce10bf7e1a5cf8a6fd463014/library/elasticsearch) (accessed 2026-12-20)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.server.elasticsearch.8`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.server.elasticsearch.8.html",
      "url": "https://velella.sh/offing/rules/container.server.elasticsearch.8.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.server.elasticsearch.8.html",
      "headline": "elasticsearch official image: Elasticsearch 8 end of the Elastic Support Term — dates, impact, migration",
      "description": "Elastic Product and Version End of Life Policy publishes 2027-07-15 for the end of the Elastic Support Term of Elasticsearch 8.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "elasticsearch official image: Elasticsearch 8 end of the Elastic Support Term",
        "identifier": "pkg:docker/library/elasticsearch"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Elastic Product and Version End of Life Policy",
          "url": "https://www.elastic.co/support/eol"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Images library/elasticsearch",
          "url": "https://raw.githubusercontent.com/docker-library/official-images/4487920cec492d70ce10bf7e1a5cf8a6fd463014/library/elasticsearch"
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
      "@id": "https://velella.sh/offing/rules/container.server.elasticsearch.8.html#faq",
      "url": "https://velella.sh/offing/rules/container.server.elasticsearch.8.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/elasticsearch?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-07-15. Affected versions: vers:semver/8.19.26. Source: Elastic Product and Version End of Life Policy (https://www.elastic.co/support/eol)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/elasticsearch?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/elasticsearch."
          }
        }
      ]
    }
  ]
}
</script>
