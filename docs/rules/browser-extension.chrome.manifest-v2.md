---
title: "Chrome 139 removed Manifest V2 support — dates, impact, migration"
description: "Chrome 139 and later cannot run Manifest V2 extensions, including enterprise installations. The date marks the Chrome 139 stable release."
layout: doc
permalink: "/rules/browser-extension.chrome.manifest-v2.html"
canonical_url: "https://velella.sh/offing/rules/browser-extension.chrome.manifest-v2.html"
image: "/assets/og/browser-extension.chrome.manifest-v2.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/browser-extension.chrome.manifest-v2.json"
---

# Chrome 139 removed Manifest V2 support

**Removed** as of 2025-08-05. Replacement: Manifest V3. Source: [Chrome Manifest V2 support timeline](https://developer.chrome.com/docs/extensions/develop/migrate/mv2-deprecation-timeline.md).

Check a version:

```bash
offing check pkg:generic/browser-extension/chrome/manifest
```

Chrome 139 and later cannot run Manifest V2 extensions, including enterprise installations. The date marks the Chrome 139 stable release.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/browser-extension/chrome/manifest` |
| Affected versions | `vers:intdot/2` |
| Date from the source | 2025-08-05 |
| Replacement | Manifest V3 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@34, drafted by the `browser-extensions` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `browser-extension.chrome.manifest-v2` |

## Sources

- [Chrome Manifest V2 support timeline](https://developer.chrome.com/docs/extensions/develop/migrate/mv2-deprecation-timeline.md) (accessed 2026-12-20)
- [Chrome 139 stable release notes](https://developer.chrome.com/release-notes/139.md) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Same ecosystem

- [Chrome Manifest V3 drops chrome.browserAction](browser-extension.chrome.browseraction.html)
- [Microsoft Edge ended consumer support for Manifest V2](browser-extension.edge-consumer.manifest-v2.html)
- [Microsoft Edge Manifest V3 drops chrome.browserAction](browser-extension.edge.browseraction.html)
- [Firefox extension.getURL is deprecated](browser-extension.firefox.extension-geturl.html)
- [Bazel LTS 4 end of life](infrastructure.bazel.end-of-life-4.html)
- [Bazel LTS 5 end of life](infrastructure.bazel.end-of-life-5.html)
- [Bazel LTS 6 end of life](infrastructure.bazel.end-of-life-6.html)
- [Bazel LTS 7 end of life](infrastructure.bazel.end-of-life-7.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `browser-extension.chrome.manifest-v2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/browser-extension.chrome.manifest-v2.html",
      "url": "https://velella.sh/offing/rules/browser-extension.chrome.manifest-v2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/browser-extension.chrome.manifest-v2.html",
      "headline": "Chrome 139 removed Manifest V2 support — dates, impact, migration",
      "description": "Chrome 139 and later cannot run Manifest V2 extensions, including enterprise installations. The date marks the Chrome 139 stable release.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "removed",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Chrome 139 removed Manifest V2 support",
        "identifier": "pkg:generic/browser-extension/chrome/manifest"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Chrome Manifest V2 support timeline",
          "url": "https://developer.chrome.com/docs/extensions/develop/migrate/mv2-deprecation-timeline.md"
        },
        {
          "@type": "CreativeWork",
          "name": "Chrome 139 stable release notes",
          "url": "https://developer.chrome.com/release-notes/139.md"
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
      "@id": "https://velella.sh/offing/rules/browser-extension.chrome.manifest-v2.html#faq",
      "url": "https://velella.sh/offing/rules/browser-extension.chrome.manifest-v2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/browser-extension/chrome/manifest?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2025-08-05. Affected versions: vers:intdot/2. Source: Chrome Manifest V2 support timeline (https://developer.chrome.com/docs/extensions/develop/migrate/mv2-deprecation-timeline.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/browser-extension/chrome/manifest?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Manifest V3"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/browser-extension/chrome/manifest?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/browser-extension/chrome/manifest."
          }
        }
      ]
    }
  ]
}
</script>
