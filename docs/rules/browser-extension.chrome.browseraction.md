---
title: "Chrome Manifest V3 drops chrome.browserAction — dates, impact, migration"
description: "Chrome restricts chrome.browserAction to Manifest V2. Manifest V3 uses the unified chrome.action API."
layout: doc
permalink: "/rules/browser-extension.chrome.browseraction.html"
canonical_url: "https://velella.sh/offing/rules/browser-extension.chrome.browseraction.html"
image: "/assets/og/browser-extension.chrome.browseraction.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/browser-extension.chrome.browseraction.json"
---

# Chrome Manifest V3 drops chrome.browserAction

**Removed.** The source gives no day. Replacement: chrome.action. Source: [Chrome browserAction availability](https://developer.chrome.com/docs/extensions/mv2/reference/browserAction.md).

Check a version:

```bash
offing check pkg:generic/browser-extension/chrome/symbol/chrome.browserAction
```

Chrome restricts chrome.browserAction to Manifest V2. Manifest V3 uses the unified chrome.action API.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/browser-extension/chrome/symbol/chrome.browserAction` |
| Affected versions | `vers:intdot/3` |
| Date from the source | The source gives no day |
| Replacement | chrome.action |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@34, drafted by the `browser-extensions` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `browser-extension.chrome.browseraction` |

## Sources

- [Chrome browserAction availability](https://developer.chrome.com/docs/extensions/mv2/reference/browserAction.md) (accessed 2026-12-20)
- [Chrome migration to the action API](https://developer.chrome.com/docs/extensions/develop/migrate/api-calls.md) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Same ecosystem

- [Chrome 139 removed Manifest V2 support](browser-extension.chrome.manifest-v2.html)
- [Microsoft Edge ended consumer support for Manifest V2](browser-extension.edge-consumer.manifest-v2.html)
- [Microsoft Edge Manifest V3 drops chrome.browserAction](browser-extension.edge.browseraction.html)
- [Firefox extension.getURL is deprecated](browser-extension.firefox.extension-geturl.html)
- [Bazel LTS 4 end of life](infrastructure.bazel.end-of-life-4.html)
- [Bazel LTS 5 end of life](infrastructure.bazel.end-of-life-5.html)
- [Bazel LTS 6 end of life](infrastructure.bazel.end-of-life-6.html)
- [Bazel LTS 7 end of life](infrastructure.bazel.end-of-life-7.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `browser-extension.chrome.browseraction`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/browser-extension.chrome.browseraction.html",
      "url": "https://velella.sh/offing/rules/browser-extension.chrome.browseraction.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/browser-extension.chrome.browseraction.html",
      "headline": "Chrome Manifest V3 drops chrome.browserAction — dates, impact, migration",
      "description": "Chrome restricts chrome.browserAction to Manifest V2. Manifest V3 uses the unified chrome.action API.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "removed",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Chrome Manifest V3 drops chrome.browserAction",
        "identifier": "pkg:generic/browser-extension/chrome/symbol/chrome.browserAction"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Chrome browserAction availability",
          "url": "https://developer.chrome.com/docs/extensions/mv2/reference/browserAction.md"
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
      "@id": "https://velella.sh/offing/rules/browser-extension.chrome.browseraction.html#faq",
      "url": "https://velella.sh/offing/rules/browser-extension.chrome.browseraction.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/browser-extension/chrome/symbol/chrome.browserAction?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed. The source gives no day. Affected versions: vers:intdot/3. Source: Chrome browserAction availability (https://developer.chrome.com/docs/extensions/mv2/reference/browserAction.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/browser-extension/chrome/symbol/chrome.browserAction?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "chrome.action"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/browser-extension/chrome/symbol/chrome.browserAction?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/browser-extension/chrome/symbol/chrome.browserAction."
          }
        }
      ]
    }
  ]
}
</script>
