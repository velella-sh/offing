---
title: "Firefox extension.getURL is deprecated — dates, impact, migration"
description: "Mozilla marks browser.extension.getURL as deprecated and directs extensions to browser.runtime.getURL."
layout: doc
permalink: "/rules/browser-extension.firefox.extension-geturl.html"
canonical_url: "https://velella.sh/offing/rules/browser-extension.firefox.extension-geturl.html"
image: "/assets/og/browser-extension.firefox.extension-geturl.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/browser-extension.firefox.extension-geturl.json"
---

# Firefox extension.getURL is deprecated

**Deprecated.** The source gives no day. Replacement: browser.runtime.getURL. Source: [Mozilla extension.getURL deprecation](https://raw.githubusercontent.com/mdn/content/1423d75af3a0c074689bcc2fc39b48650f7ae7c4/files/en-us/mozilla/add-ons/webextensions/api/extension/geturl/index.md).

Check a version:

```bash
offing check pkg:generic/browser-extension/firefox/symbol/browser.extension.getURL
```

Mozilla marks browser.extension.getURL as deprecated and directs extensions to browser.runtime.getURL.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/browser-extension/firefox/symbol/browser.extension.getURL` |
| Affected versions | `vers:intdot/2\|3` |
| Date from the source | The source gives no day |
| Replacement | browser.runtime.getURL |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@34, drafted by the `browser-extensions` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `browser-extension.firefox.extension-geturl` |

## Sources

- [Mozilla extension.getURL deprecation](https://raw.githubusercontent.com/mdn/content/1423d75af3a0c074689bcc2fc39b48650f7ae7c4/files/en-us/mozilla/add-ons/webextensions/api/extension/geturl/index.md) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Same ecosystem

- [Chrome Manifest V3 drops chrome.browserAction](browser-extension.chrome.browseraction.html)
- [Chrome 139 removed Manifest V2 support](browser-extension.chrome.manifest-v2.html)
- [Microsoft Edge ended consumer support for Manifest V2](browser-extension.edge-consumer.manifest-v2.html)
- [Microsoft Edge Manifest V3 drops chrome.browserAction](browser-extension.edge.browseraction.html)
- [Bazel LTS 4 end of life](infrastructure.bazel.end-of-life-4.html)
- [Bazel LTS 5 end of life](infrastructure.bazel.end-of-life-5.html)
- [Bazel LTS 6 end of life](infrastructure.bazel.end-of-life-6.html)
- [Bazel LTS 7 end of life](infrastructure.bazel.end-of-life-7.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `browser-extension.firefox.extension-geturl`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/browser-extension.firefox.extension-geturl.html",
      "url": "https://velella.sh/offing/rules/browser-extension.firefox.extension-geturl.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/browser-extension.firefox.extension-geturl.html",
      "headline": "Firefox extension.getURL is deprecated — dates, impact, migration",
      "description": "Mozilla marks browser.extension.getURL as deprecated and directs extensions to browser.runtime.getURL.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "deprecated",
        "infrastructure",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Firefox extension.getURL is deprecated",
        "identifier": "pkg:generic/browser-extension/firefox/symbol/browser.extension.getURL"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Mozilla extension.getURL deprecation",
          "url": "https://raw.githubusercontent.com/mdn/content/1423d75af3a0c074689bcc2fc39b48650f7ae7c4/files/en-us/mozilla/add-ons/webextensions/api/extension/geturl/index.md"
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
      "@id": "https://velella.sh/offing/rules/browser-extension.firefox.extension-geturl.html#faq",
      "url": "https://velella.sh/offing/rules/browser-extension.firefox.extension-geturl.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/browser-extension/firefox/symbol/browser.extension.getURL?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:intdot/2|3. Source: Mozilla extension.getURL deprecation (https://raw.githubusercontent.com/mdn/content/1423d75af3a0c074689bcc2fc39b48650f7ae7c4/files/en-us/mozilla/add-ons/webextensions/api/extension/geturl/index.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/browser-extension/firefox/symbol/browser.extension.getURL?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "browser.runtime.getURL"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/browser-extension/firefox/symbol/browser.extension.getURL?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/browser-extension/firefox/symbol/browser.extension.getURL."
          }
        }
      ]
    }
  ]
}
</script>
