---
title: "rabbitmq official image: RabbitMQ 3.12 end of community support — dates, impact, migration"
description: "RabbitMQ Release Information publishes 2024-02-29 for the end of community support of RabbitMQ 3.12. The Docker Official Images definition ties these tags to that release line."
layout: doc
permalink: "/rules/container.server.rabbitmq.3.12.html"
canonical_url: "https://velella.sh/offing/rules/container.server.rabbitmq.3.12.html"
image: "/assets/og/container.server.rabbitmq.3.12.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.server.rabbitmq.3.12.json"
---

# rabbitmq official image: RabbitMQ 3.12 end of community support

**End of support** as of 2024-02-29. Source: [RabbitMQ Release Information](https://www.rabbitmq.com/release-information).

Check a version:

```bash
offing check pkg:docker/library/rabbitmq
```

RabbitMQ Release Information publishes 2024-02-29 for the end of community support of RabbitMQ 3.12. The Docker Official Images definition ties these tags to that release line.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/rabbitmq` |
| Affected versions | `vers:semver/3.12-alpine\|3.12-management\|3.12-management-alpine\|3.12\|3.12.14-alpine\|3.12.14-management\|3.12.14-management-alpine\|3.12.14` |
| Date from the source | 2024-02-29 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-container` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.server.rabbitmq.3.12` |

## Sources

- [RabbitMQ Release Information](https://www.rabbitmq.com/release-information) (accessed 2026-12-20)
- [Docker Official Images library/rabbitmq](https://raw.githubusercontent.com/docker-library/official-images/57c55132670f2bd86384dc4481a5593cb5483f4a/library/rabbitmq) (accessed 2026-12-20)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [rabbitmq official image: RabbitMQ 3.13 end of community support](container.server.rabbitmq.3.13.html)
- [rabbitmq official image: RabbitMQ 4.0 end of community support](container.server.rabbitmq.4.0.html)
- [rabbitmq official image: RabbitMQ 4.1 end of community support](container.server.rabbitmq.4.1.html)
- [rabbitmq official image: RabbitMQ 4.2 end of community support](container.server.rabbitmq.4.2.html)
- [rabbitmq official image: RabbitMQ 4.3 end of community support](container.server.rabbitmq.4.3.html)
- [rabbitmq official image: RabbitMQ 4.4 end of community support](container.server.rabbitmq.4.4.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.server.rabbitmq.3.12`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.server.rabbitmq.3.12.html",
      "url": "https://velella.sh/offing/rules/container.server.rabbitmq.3.12.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.server.rabbitmq.3.12.html",
      "headline": "rabbitmq official image: RabbitMQ 3.12 end of community support — dates, impact, migration",
      "description": "RabbitMQ Release Information publishes 2024-02-29 for the end of community support of RabbitMQ 3.12. The Docker Official Images definition ties these tags to that release line.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-support",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "rabbitmq official image: RabbitMQ 3.12 end of community support",
        "identifier": "pkg:docker/library/rabbitmq"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "RabbitMQ Release Information",
          "url": "https://www.rabbitmq.com/release-information"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Images library/rabbitmq",
          "url": "https://raw.githubusercontent.com/docker-library/official-images/57c55132670f2bd86384dc4481a5593cb5483f4a/library/rabbitmq"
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
      "@id": "https://velella.sh/offing/rules/container.server.rabbitmq.3.12.html#faq",
      "url": "https://velella.sh/offing/rules/container.server.rabbitmq.3.12.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/rabbitmq?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2024-02-29. Affected versions: vers:semver/3.12-alpine|3.12-management|3.12-management-alpine|3.12|3.12.14-alpine|3.12.14-management|3.12.14-management-alpine|3.12.14. Source: RabbitMQ Release Information (https://www.rabbitmq.com/release-information)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/rabbitmq?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/rabbitmq."
          }
        }
      ]
    }
  ]
}
</script>
