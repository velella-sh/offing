---
title: "Unity Editor 6000.3 end of life — dates, impact, migration"
description: "Unity publishes December 2027 as the end of standard LTS coverage for Unity 6.3."
layout: doc
permalink: "/rules/infrastructure.unity.end-of-life-6000.3.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.unity.end-of-life-6000.3.html"
image: "/assets/og/infrastructure.unity.end-of-life-6000.3.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.unity.end-of-life-6000.3.json"
---

# Unity Editor 6000.3 end of life

**Scheduled end of life** as of 2027-12-31. Source: [Unity 6 release support](https://unity.com/releases/unity-6/support).

Check a version:

```bash
offing check pkg:chocolatey/unity
```

Unity publishes December 2027 as the end of standard LTS coverage for Unity 6.3.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `infrastructure` |
| Component | `pkg:chocolatey/unity` |
| Affected versions | `vers:intdot/>=6000.3\|<6000.4` |
| Date from the source | 2027-12-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@31, drafted by the `dev-tools` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.unity.end-of-life-6000.3` |

## Sources

- [Unity 6 release support](https://unity.com/releases/unity-6/support) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Unity Editor 2021.3 end of life](infrastructure.unity.end-of-life-2021.3.html)
- [Unity Editor 6000.0 end of life](infrastructure.unity.end-of-life-6000.0.html)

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.unity.end-of-life-6000.3`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.unity.end-of-life-6000.3.html",
      "url": "https://velella.sh/offing/rules/infrastructure.unity.end-of-life-6000.3.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.unity.end-of-life-6000.3.html",
      "headline": "Unity Editor 6000.3 end of life — dates, impact, migration",
      "description": "Unity publishes December 2027 as the end of standard LTS coverage for Unity 6.3.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "infrastructure",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Unity Editor 6000.3 end of life",
        "identifier": "pkg:chocolatey/unity"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Unity 6 release support",
          "url": "https://unity.com/releases/unity-6/support"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.unity.end-of-life-6000.3.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.unity.end-of-life-6000.3.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:chocolatey/unity?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-12-31. Affected versions: vers:intdot/>=6000.3|\u003c6000.4. Source: Unity 6 release support (https://unity.com/releases/unity-6/support)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:chocolatey/unity?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:chocolatey/unity."
          }
        }
      ]
    }
  ]
}
</script>
