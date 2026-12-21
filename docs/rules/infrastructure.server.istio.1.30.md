---
title: "Istio 1.30 end of life — dates, impact, migration"
description: "Istio supported releases publishes 2026-12-17 for the end of life of Istio 1.30."
layout: doc
permalink: "/rules/infrastructure.server.istio.1.30.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.server.istio.1.30.html"
image: "/assets/og/infrastructure.server.istio.1.30.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.server.istio.1.30.json"
---

# Istio 1.30 end of life

**End of life** as of 2026-12-17. Source: [Istio supported releases](https://istio.io/latest/docs/releases/supported-releases/).

Check a version:

```bash
offing check pkg:generic/istio
```

Istio supported releases publishes 2026-12-17 for the end of life of Istio 1.30.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/istio` |
| Affected versions | `vers:semver/>=1.30.0\|<1.31.0` |
| Date from the source | 2026-12-17 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-infrastructure` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.server.istio.1.30` |

## Sources

- [Istio supported releases](https://istio.io/latest/docs/releases/supported-releases/) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Istio 1.13 end of life](infrastructure.server.istio.1.13.html)
- [Istio 1.14 end of life](infrastructure.server.istio.1.14.html)
- [Istio 1.15 end of life](infrastructure.server.istio.1.15.html)
- [Istio 1.16 end of life](infrastructure.server.istio.1.16.html)
- [Istio 1.17 end of life](infrastructure.server.istio.1.17.html)
- [Istio 1.18 end of life](infrastructure.server.istio.1.18.html)
- [Istio 1.19 end of life](infrastructure.server.istio.1.19.html)
- [Istio 1.20 end of life](infrastructure.server.istio.1.20.html)
- [Istio 1.21 end of life](infrastructure.server.istio.1.21.html)
- [Istio 1.22 end of life](infrastructure.server.istio.1.22.html)
- [Istio 1.23 end of life](infrastructure.server.istio.1.23.html)
- [Istio 1.24 end of life](infrastructure.server.istio.1.24.html)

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.server.istio.1.30`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.server.istio.1.30.html",
      "url": "https://velella.sh/offing/rules/infrastructure.server.istio.1.30.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.server.istio.1.30.html",
      "headline": "Istio 1.30 end of life — dates, impact, migration",
      "description": "Istio supported releases publishes 2026-12-17 for the end of life of Istio 1.30.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Istio 1.30 end of life",
        "identifier": "pkg:generic/istio"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Istio supported releases",
          "url": "https://istio.io/latest/docs/releases/supported-releases/"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.server.istio.1.30.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.server.istio.1.30.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/istio?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2026-12-17. Affected versions: vers:semver/>=1.30.0|\u003c1.31.0. Source: Istio supported releases (https://istio.io/latest/docs/releases/supported-releases/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/istio?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/istio."
          }
        }
      ]
    }
  ]
}
</script>
