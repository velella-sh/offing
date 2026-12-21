---
title: "RabbitMQ 4.3 end of community support — dates, impact, migration"
description: "RabbitMQ Release Information publishes 2027-01-31 for the end of community support of RabbitMQ 4.3."
layout: doc
permalink: "/rules/infrastructure.server.rabbitmq.4.3.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.server.rabbitmq.4.3.html"
image: "/assets/og/infrastructure.server.rabbitmq.4.3.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.server.rabbitmq.4.3.json"
---

# RabbitMQ 4.3 end of community support

**Scheduled end of life** as of 2027-01-31. Source: [RabbitMQ Release Information](https://www.rabbitmq.com/release-information).

Check a version:

```bash
offing check pkg:generic/rabbitmq
```

RabbitMQ Release Information publishes 2027-01-31 for the end of community support of RabbitMQ 4.3.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/rabbitmq` |
| Affected versions | `vers:semver/>=4.3.0\|<4.4.0` |
| Date from the source | 2027-01-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-infrastructure` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.server.rabbitmq.4.3` |

## Sources

- [RabbitMQ Release Information](https://www.rabbitmq.com/release-information) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [RabbitMQ 3.12 end of community support](infrastructure.server.rabbitmq.3.12.html)
- [RabbitMQ 3.13 end of community support](infrastructure.server.rabbitmq.3.13.html)
- [RabbitMQ 4.0 end of community support](infrastructure.server.rabbitmq.4.0.html)
- [RabbitMQ 4.1 end of community support](infrastructure.server.rabbitmq.4.1.html)
- [RabbitMQ 4.2 end of community support](infrastructure.server.rabbitmq.4.2.html)
- [RabbitMQ 4.4 end of community support](infrastructure.server.rabbitmq.4.4.html)

### Same ecosystem

- [Chrome Manifest V3 drops chrome.browserAction](browser-extension.chrome.browseraction.html)
- [Chrome 139 removed Manifest V2 support](browser-extension.chrome.manifest-v2.html)
- [Microsoft Edge ended consumer support for Manifest V2](browser-extension.edge-consumer.manifest-v2.html)
- [Microsoft Edge Manifest V3 drops chrome.browserAction](browser-extension.edge.browseraction.html)
- [Firefox extension.getURL is deprecated](browser-extension.firefox.extension-geturl.html)
- [Bazel LTS 4 end of life](infrastructure.bazel.end-of-life-4.html)
- [Bazel LTS 5 end of life](infrastructure.bazel.end-of-life-5.html)
- [Bazel LTS 6 end of life](infrastructure.bazel.end-of-life-6.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.server.rabbitmq.4.3`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.server.rabbitmq.4.3.html",
      "url": "https://velella.sh/offing/rules/infrastructure.server.rabbitmq.4.3.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.server.rabbitmq.4.3.html",
      "headline": "RabbitMQ 4.3 end of community support — dates, impact, migration",
      "description": "RabbitMQ Release Information publishes 2027-01-31 for the end of community support of RabbitMQ 4.3.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "infrastructure",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "RabbitMQ 4.3 end of community support",
        "identifier": "pkg:generic/rabbitmq"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "RabbitMQ Release Information",
          "url": "https://www.rabbitmq.com/release-information"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/infrastructure.server.rabbitmq.4.3.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.server.rabbitmq.4.3.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/rabbitmq?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-01-31. Affected versions: vers:semver/>=4.3.0|\u003c4.4.0. Source: RabbitMQ Release Information (https://www.rabbitmq.com/release-information)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/rabbitmq?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/rabbitmq."
          }
        }
      ]
    }
  ]
}
</script>
