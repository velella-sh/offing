---
title: "Keycloak 26.8 end of community support — dates, impact, migration"
description: "Keycloak 27 announcement and 26.8 support publishes 2027-09-30 for the end of community support of Keycloak 26.8."
layout: doc
permalink: "/rules/infrastructure.server.keycloak.26.8.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.server.keycloak.26.8.html"
image: "/assets/og/infrastructure.server.keycloak.26.8.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.server.keycloak.26.8.json"
---

# Keycloak 26.8 end of community support

**Scheduled end of life** as of 2027-09-30. Source: [Keycloak 27 announcement and 26.8 support](https://www.keycloak.org/2026/12/keycloak-27-breaking-changes).

Check a version:

```bash
offing check pkg:generic/keycloak
```

Keycloak 27 announcement and 26.8 support publishes 2027-09-30 for the end of community support of Keycloak 26.8.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/keycloak` |
| Affected versions | `vers:semver/>=26.8.0\|<26.9.0` |
| Date from the source | 2027-09-30 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-infrastructure` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.server.keycloak.26.8` |

## Sources

- [Keycloak 27 announcement and 26.8 support](https://www.keycloak.org/2026/12/keycloak-27-breaking-changes) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.server.keycloak.26.8`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.server.keycloak.26.8.html",
      "url": "https://velella.sh/offing/rules/infrastructure.server.keycloak.26.8.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.server.keycloak.26.8.html",
      "headline": "Keycloak 26.8 end of community support — dates, impact, migration",
      "description": "Keycloak 27 announcement and 26.8 support publishes 2027-09-30 for the end of community support of Keycloak 26.8.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "infrastructure",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Keycloak 26.8 end of community support",
        "identifier": "pkg:generic/keycloak"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Keycloak 27 announcement and 26.8 support",
          "url": "https://www.keycloak.org/2026/12/keycloak-27-breaking-changes"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.server.keycloak.26.8.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.server.keycloak.26.8.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/keycloak?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-09-30. Affected versions: vers:semver/>=26.8.0|\u003c26.9.0. Source: Keycloak 27 announcement and 26.8 support (https://www.keycloak.org/2026/12/keycloak-27-breaking-changes)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/keycloak?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/keycloak."
          }
        }
      ]
    }
  ]
}
</script>
