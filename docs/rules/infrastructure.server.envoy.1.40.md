---
title: "Envoy Proxy 1.40 end of life — dates, impact, migration"
description: "Envoy Proxy release process publishes 2027-10-13 for the end of life of Envoy Proxy 1.40."
layout: doc
permalink: "/rules/infrastructure.server.envoy.1.40.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.server.envoy.1.40.html"
image: "/assets/og/infrastructure.server.envoy.1.40.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.server.envoy.1.40.json"
---

# Envoy Proxy 1.40 end of life

**Scheduled end of life** as of 2027-10-13. Source: [Envoy Proxy release process](https://raw.githubusercontent.com/envoyproxy/envoy/main/RELEASES.md).

Check a version:

```bash
offing check pkg:generic/envoy
```

Envoy Proxy release process publishes 2027-10-13 for the end of life of Envoy Proxy 1.40.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/envoy` |
| Affected versions | `vers:semver/>=1.40.0\|<1.41.0` |
| Date from the source | 2027-10-13 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-infrastructure` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.server.envoy.1.40` |

## Sources

- [Envoy Proxy release process](https://raw.githubusercontent.com/envoyproxy/envoy/main/RELEASES.md) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Envoy Proxy 1.12 end of life](infrastructure.server.envoy.1.12.html)
- [Envoy Proxy 1.13 end of life](infrastructure.server.envoy.1.13.html)
- [Envoy Proxy 1.14 end of life](infrastructure.server.envoy.1.14.html)
- [Envoy Proxy 1.15 end of life](infrastructure.server.envoy.1.15.html)
- [Envoy Proxy 1.16 end of life](infrastructure.server.envoy.1.16.html)
- [Envoy Proxy 1.17 end of life](infrastructure.server.envoy.1.17.html)
- [Envoy Proxy 1.18 end of life](infrastructure.server.envoy.1.18.html)
- [Envoy Proxy 1.19 end of life](infrastructure.server.envoy.1.19.html)
- [Envoy Proxy 1.20 end of life](infrastructure.server.envoy.1.20.html)
- [Envoy Proxy 1.21 end of life](infrastructure.server.envoy.1.21.html)
- [Envoy Proxy 1.22 end of life](infrastructure.server.envoy.1.22.html)
- [Envoy Proxy 1.23 end of life](infrastructure.server.envoy.1.23.html)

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.server.envoy.1.40`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.server.envoy.1.40.html",
      "url": "https://velella.sh/offing/rules/infrastructure.server.envoy.1.40.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.server.envoy.1.40.html",
      "headline": "Envoy Proxy 1.40 end of life — dates, impact, migration",
      "description": "Envoy Proxy release process publishes 2027-10-13 for the end of life of Envoy Proxy 1.40.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "infrastructure",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Envoy Proxy 1.40 end of life",
        "identifier": "pkg:generic/envoy"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Envoy Proxy release process",
          "url": "https://raw.githubusercontent.com/envoyproxy/envoy/main/RELEASES.md"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.server.envoy.1.40.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.server.envoy.1.40.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/envoy?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-10-13. Affected versions: vers:semver/>=1.40.0|\u003c1.41.0. Source: Envoy Proxy release process (https://raw.githubusercontent.com/envoyproxy/envoy/main/RELEASES.md)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/envoy?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/envoy."
          }
        }
      ]
    }
  ]
}
</script>
