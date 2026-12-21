---
title: "Microsoft Edge Manifest V3 drops chrome.browserAction — dates, impact, migration"
description: "Microsoft Edge restricts chrome.browserAction to Manifest V2. Manifest V3 uses the unified chrome.action API."
layout: doc
permalink: "/rules/browser-extension.edge.browseraction.html"
canonical_url: "https://velella.sh/offing/rules/browser-extension.edge.browseraction.html"
image: "/assets/og/browser-extension.edge.browseraction.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/browser-extension.edge.browseraction.json"
---

# Microsoft Edge Manifest V3 drops chrome.browserAction

**Removed.** The source gives no day. Replacement: chrome.action. Source: [Microsoft Edge supported extension APIs](https://raw.githubusercontent.com/MicrosoftDocs/edge-developer/4f89c2e31cbbc2dc0c0ea0e6efc4b77fbc331eef/microsoft-edge/extensions/developer-guide/api-support.md).

Check a version:

```bash
offing check pkg:generic/browser-extension/edge/symbol/chrome.browserAction
```

Microsoft Edge restricts chrome.browserAction to Manifest V2. Manifest V3 uses the unified chrome.action API.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/browser-extension/edge/symbol/chrome.browserAction` |
| Affected versions | `vers:intdot/3` |
| Date from the source | The source gives no day |
| Replacement | chrome.action |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@34, drafted by the `browser-extensions` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `browser-extension.edge.browseraction` |

## Sources

- [Microsoft Edge supported extension APIs](https://raw.githubusercontent.com/MicrosoftDocs/edge-developer/4f89c2e31cbbc2dc0c0ea0e6efc4b77fbc331eef/microsoft-edge/extensions/developer-guide/api-support.md) (accessed 2026-12-20)
- [Chrome migration to the action API](https://developer.chrome.com/docs/extensions/develop/migrate/api-calls.md) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Same ecosystem

- [Chrome Manifest V3 drops chrome.browserAction](browser-extension.chrome.browseraction.html)
- [Chrome 139 removed Manifest V2 support](browser-extension.chrome.manifest-v2.html)
- [Microsoft Edge ended consumer support for Manifest V2](browser-extension.edge-consumer.manifest-v2.html)
- [Firefox extension.getURL is deprecated](browser-extension.firefox.extension-geturl.html)
- [Bazel LTS 4 end of life](infrastructure.bazel.end-of-life-4.html)
- [Bazel LTS 5 end of life](infrastructure.bazel.end-of-life-5.html)
- [Bazel LTS 6 end of life](infrastructure.bazel.end-of-life-6.html)
- [Bazel LTS 7 end of life](infrastructure.bazel.end-of-life-7.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `browser-extension.edge.browseraction`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/browser-extension.edge.browseraction.html",
      "url": "https://velella.sh/offing/rules/browser-extension.edge.browseraction.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/browser-extension.edge.browseraction.html",
      "headline": "Microsoft Edge Manifest V3 drops chrome.browserAction — dates, impact, migration",
      "description": "Microsoft Edge restricts chrome.browserAction to Manifest V2. Manifest V3 uses the unified chrome.action API.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "removed",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft Edge Manifest V3 drops chrome.browserAction",
        "identifier": "pkg:generic/browser-extension/edge/symbol/chrome.browserAction"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft Edge supported extension APIs",
          "url": "https://raw.githubusercontent.com/MicrosoftDocs/edge-developer/4f89c2e31cbbc2dc0c0ea0e6efc4b77fbc331eef/microsoft-edge/extensions/developer-guide/api-support.md"
        },
        {
          "@type": "CreativeWork",
          "name": "Chrome migration to the action API",
          "url": "https://developer.chrome.com/docs/extensions/develop/migrate/api-calls.md"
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
      "@id": "https://velella.sh/offing/rules/browser-extension.edge.browseraction.html#faq",
      "url": "https://velella.sh/offing/rules/browser-extension.edge.browseraction.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/browser-extension/edge/symbol/chrome.browserAction?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed. The source gives no day. Affected versions: vers:intdot/3. Source: Microsoft Edge supported extension APIs (https://raw.githubusercontent.com/MicrosoftDocs/edge-developer/4f89c2e31cbbc2dc0c0ea0e6efc4b77fbc331eef/microsoft-edge/extensions/developer-guide/api-support.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/browser-extension/edge/symbol/chrome.browserAction?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "chrome.action"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/browser-extension/edge/symbol/chrome.browserAction?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/browser-extension/edge/symbol/chrome.browserAction."
          }
        }
      ]
    }
  ]
}
</script>
