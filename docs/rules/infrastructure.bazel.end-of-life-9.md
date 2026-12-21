---
title: "Bazel LTS 9 end of life — dates, impact, migration"
description: "The Bazel support matrix lists Dec 2028 as the end of support for LTS major 9."
layout: doc
permalink: "/rules/infrastructure.bazel.end-of-life-9.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.bazel.end-of-life-9.html"
image: "/assets/og/infrastructure.bazel.end-of-life-9.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.bazel.end-of-life-9.json"
---

# Bazel LTS 9 end of life

**Scheduled end of life** as of 2028-12-31. Source: [Bazel release model and support matrix](https://bazel.build/release).

Check a version:

```bash
offing check pkg:github/bazelbuild/bazel
```

The Bazel support matrix lists Dec 2028 as the end of support for LTS major 9.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `infrastructure` |
| Component | `pkg:github/bazelbuild/bazel` |
| Affected versions | `vers:semver/>=9.0.0\|<10.0.0-0` |
| Date from the source | 2028-12-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@31, drafted by the `dev-tools` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.bazel.end-of-life-9` |

## Sources

- [Bazel release model and support matrix](https://bazel.build/release) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Bazel LTS 4 end of life](infrastructure.bazel.end-of-life-4.html)
- [Bazel LTS 5 end of life](infrastructure.bazel.end-of-life-5.html)
- [Bazel LTS 6 end of life](infrastructure.bazel.end-of-life-6.html)
- [Bazel LTS 7 end of life](infrastructure.bazel.end-of-life-7.html)
- [Bazel LTS 8 end of life](infrastructure.bazel.end-of-life-8.html)

### Same ecosystem

- [Chrome Manifest V3 drops chrome.browserAction](browser-extension.chrome.browseraction.html)
- [Chrome 139 removed Manifest V2 support](browser-extension.chrome.manifest-v2.html)
- [Microsoft Edge ended consumer support for Manifest V2](browser-extension.edge-consumer.manifest-v2.html)
- [Microsoft Edge Manifest V3 drops chrome.browserAction](browser-extension.edge.browseraction.html)
- [Firefox extension.getURL is deprecated](browser-extension.firefox.extension-geturl.html)
- [GitHub REST API 2022-11-28 end of support](infrastructure.github-rest-api.2022-11-28.html)
- [Godot 1.0 end of life](infrastructure.godot.end-of-life-1.0.html)
- [Godot 1.1 end of life](infrastructure.godot.end-of-life-1.1.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.bazel.end-of-life-9`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.bazel.end-of-life-9.html",
      "url": "https://velella.sh/offing/rules/infrastructure.bazel.end-of-life-9.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.bazel.end-of-life-9.html",
      "headline": "Bazel LTS 9 end of life — dates, impact, migration",
      "description": "The Bazel support matrix lists Dec 2028 as the end of support for LTS major 9.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "infrastructure",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Bazel LTS 9 end of life",
        "identifier": "pkg:github/bazelbuild/bazel"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Bazel release model and support matrix",
          "url": "https://bazel.build/release"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.bazel.end-of-life-9.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.bazel.end-of-life-9.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/bazelbuild/bazel?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2028-12-31. Affected versions: vers:semver/>=9.0.0|\u003c10.0.0-0. Source: Bazel release model and support matrix (https://bazel.build/release)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/bazelbuild/bazel?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/bazelbuild/bazel."
          }
        }
      ]
    }
  ]
}
</script>
