---
title: "Microsoft Edge ended consumer support for Manifest V2 — dates, impact, migration"
description: "Microsoft lists November 2026 for the end of consumer support in Edge. Enterprise deployments follow a separate timeline."
layout: doc
permalink: "/rules/browser-extension.edge-consumer.manifest-v2.html"
canonical_url: "https://velella.sh/offing/rules/browser-extension.edge-consumer.manifest-v2.html"
image: "/assets/og/browser-extension.edge-consumer.manifest-v2.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/browser-extension.edge-consumer.manifest-v2.json"
---

# Microsoft Edge ended consumer support for Manifest V2

**End of support** as of 2026-11-30. Replacement: Manifest V3. Source: [Microsoft Edge timeline for migrating to Manifest V3](https://raw.githubusercontent.com/MicrosoftDocs/edge-developer/4f89c2e31cbbc2dc0c0ea0e6efc4b77fbc331eef/microsoft-edge/extensions/developer-guide/manifest-v3.md).

Check a version:

```bash
offing check pkg:generic/browser-extension/edge-consumer/manifest
```

Microsoft lists November 2026 for the end of consumer support in Edge. Enterprise deployments follow a separate timeline.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/browser-extension/edge-consumer/manifest` |
| Affected versions | `vers:intdot/2` |
| Date from the source | 2026-11-30 |
| Replacement | Manifest V3 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@34, drafted by the `browser-extensions` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `browser-extension.edge-consumer.manifest-v2` |

## Sources

- [Microsoft Edge timeline for migrating to Manifest V3](https://raw.githubusercontent.com/MicrosoftDocs/edge-developer/4f89c2e31cbbc2dc0c0ea0e6efc4b77fbc331eef/microsoft-edge/extensions/developer-guide/manifest-v3.md) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Same ecosystem

- [Chrome Manifest V3 drops chrome.browserAction](browser-extension.chrome.browseraction.html)
- [Chrome 139 removed Manifest V2 support](browser-extension.chrome.manifest-v2.html)
- [Microsoft Edge Manifest V3 drops chrome.browserAction](browser-extension.edge.browseraction.html)
- [Firefox extension.getURL is deprecated](browser-extension.firefox.extension-geturl.html)
- [Bazel LTS 4 end of life](infrastructure.bazel.end-of-life-4.html)
- [Bazel LTS 5 end of life](infrastructure.bazel.end-of-life-5.html)
- [Bazel LTS 6 end of life](infrastructure.bazel.end-of-life-6.html)
- [Bazel LTS 7 end of life](infrastructure.bazel.end-of-life-7.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `browser-extension.edge-consumer.manifest-v2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/browser-extension.edge-consumer.manifest-v2.html",
      "url": "https://velella.sh/offing/rules/browser-extension.edge-consumer.manifest-v2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/browser-extension.edge-consumer.manifest-v2.html",
      "headline": "Microsoft Edge ended consumer support for Manifest V2 — dates, impact, migration",
      "description": "Microsoft lists November 2026 for the end of consumer support in Edge. Enterprise deployments follow a separate timeline.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-support",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft Edge ended consumer support for Manifest V2",
        "identifier": "pkg:generic/browser-extension/edge-consumer/manifest"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft Edge timeline for migrating to Manifest V3",
          "url": "https://raw.githubusercontent.com/MicrosoftDocs/edge-developer/4f89c2e31cbbc2dc0c0ea0e6efc4b77fbc331eef/microsoft-edge/extensions/developer-guide/manifest-v3.md"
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
      "@id": "https://velella.sh/offing/rules/browser-extension.edge-consumer.manifest-v2.html#faq",
      "url": "https://velella.sh/offing/rules/browser-extension.edge-consumer.manifest-v2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/browser-extension/edge-consumer/manifest?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-11-30. Affected versions: vers:intdot/2. Source: Microsoft Edge timeline for migrating to Manifest V3 (https://raw.githubusercontent.com/MicrosoftDocs/edge-developer/4f89c2e31cbbc2dc0c0ea0e6efc4b77fbc331eef/microsoft-edge/extensions/developer-guide/manifest-v3.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/browser-extension/edge-consumer/manifest?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Manifest V3"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/browser-extension/edge-consumer/manifest?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/browser-extension/edge-consumer/manifest."
          }
        }
      ]
    }
  ]
}
</script>
