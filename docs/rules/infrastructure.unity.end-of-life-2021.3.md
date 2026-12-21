---
title: "Unity Editor 2021.3 end of life — dates, impact, migration"
description: "Standard Unity 2021 LTS coverage ended with the public Unity 6 launch. Unity separately offered an additional year for enterprise customers."
layout: doc
permalink: "/rules/infrastructure.unity.end-of-life-2021.3.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.unity.end-of-life-2021.3.html"
image: "/assets/og/infrastructure.unity.end-of-life-2021.3.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.unity.end-of-life-2021.3.json"
---

# Unity Editor 2021.3 end of life

**End of life** as of 2024-10-17. Source: [Unity 2021 LTS support extension](https://unity.com/blog/unity-2021-long-term-support-extended).

Check a version:

```bash
offing check pkg:chocolatey/unity
```

Standard Unity 2021 LTS coverage ended with the public Unity 6 launch. Unity separately offered an additional year for enterprise customers.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:chocolatey/unity` |
| Affected versions | `vers:intdot/>=2021.3\|<2021.4` |
| Date from the source | 2024-10-17 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@31, drafted by the `dev-tools` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.unity.end-of-life-2021.3` |

## Sources

- [Unity 2021 LTS support extension](https://unity.com/blog/unity-2021-long-term-support-extended) (accessed 2026-12-20)
- [Unity 6 release announcement](https://unity.com/blog/unity-6-features-announcement) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Unity Editor 6000.0 end of life](infrastructure.unity.end-of-life-6000.0.html)
- [Unity Editor 6000.3 end of life](infrastructure.unity.end-of-life-6000.3.html)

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.unity.end-of-life-2021.3`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.unity.end-of-life-2021.3.html",
      "url": "https://velella.sh/offing/rules/infrastructure.unity.end-of-life-2021.3.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.unity.end-of-life-2021.3.html",
      "headline": "Unity Editor 2021.3 end of life — dates, impact, migration",
      "description": "Standard Unity 2021 LTS coverage ended with the public Unity 6 launch. Unity separately offered an additional year for enterprise customers.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Unity Editor 2021.3 end of life",
        "identifier": "pkg:chocolatey/unity"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Unity 2021 LTS support extension",
          "url": "https://unity.com/blog/unity-2021-long-term-support-extended"
        },
        {
          "@type": "CreativeWork",
          "name": "Unity 6 release announcement",
          "url": "https://unity.com/blog/unity-6-features-announcement"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.unity.end-of-life-2021.3.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.unity.end-of-life-2021.3.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:chocolatey/unity?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2024-10-17. Affected versions: vers:intdot/>=2021.3|\u003c2021.4. Source: Unity 2021 LTS support extension (https://unity.com/blog/unity-2021-long-term-support-extended)."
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
