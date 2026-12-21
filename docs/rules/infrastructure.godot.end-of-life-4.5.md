---
title: "Godot 4.5 end of life — dates, impact, migration"
description: "Godot's release policy lists 4.5 as no longer supported without giving a retirement date."
layout: doc
permalink: "/rules/infrastructure.godot.end-of-life-4.5.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.godot.end-of-life-4.5.html"
image: "/assets/og/infrastructure.godot.end-of-life-4.5.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.godot.end-of-life-4.5.json"
---

# Godot 4.5 end of life

**End of life.** The source gives no day. Source: [Godot release policy](https://docs.godotengine.org/en/stable/about/release_policy.html).

Check a version:

```bash
offing check pkg:github/godotengine/godot
```

Godot's release policy lists 4.5 as no longer supported without giving a retirement date.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:github/godotengine/godot` |
| Affected versions | `vers:semver/>=4.5.0-stable\|<4.6.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@31, drafted by the `dev-tools` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.godot.end-of-life-4.5` |

## Sources

- [Godot release policy](https://docs.godotengine.org/en/stable/about/release_policy.html) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Godot 1.0 end of life](infrastructure.godot.end-of-life-1.0.html)
- [Godot 1.1 end of life](infrastructure.godot.end-of-life-1.1.html)
- [Godot 2.0 end of life](infrastructure.godot.end-of-life-2.0.html)
- [Godot 2.1 end of life](infrastructure.godot.end-of-life-2.1.html)
- [Godot 3.0 end of life](infrastructure.godot.end-of-life-3.0.html)
- [Godot 3.1 end of life](infrastructure.godot.end-of-life-3.1.html)
- [Godot 3.2 end of life](infrastructure.godot.end-of-life-3.2.html)
- [Godot 3.3 end of life](infrastructure.godot.end-of-life-3.3.html)
- [Godot 3.4 end of life](infrastructure.godot.end-of-life-3.4.html)
- [Godot 3.5 end of life](infrastructure.godot.end-of-life-3.5.html)
- [Godot 4.0 end of life](infrastructure.godot.end-of-life-4.0.html)
- [Godot 4.1 end of life](infrastructure.godot.end-of-life-4.1.html)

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.godot.end-of-life-4.5`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.godot.end-of-life-4.5.html",
      "url": "https://velella.sh/offing/rules/infrastructure.godot.end-of-life-4.5.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.godot.end-of-life-4.5.html",
      "headline": "Godot 4.5 end of life — dates, impact, migration",
      "description": "Godot's release policy lists 4.5 as no longer supported without giving a retirement date.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Godot 4.5 end of life",
        "identifier": "pkg:github/godotengine/godot"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Godot release policy",
          "url": "https://docs.godotengine.org/en/stable/about/release_policy.html"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.godot.end-of-life-4.5.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.godot.end-of-life-4.5.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/godotengine/godot?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:semver/>=4.5.0-stable|\u003c4.6.0-0. Source: Godot release policy (https://docs.godotengine.org/en/stable/about/release_policy.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/godotengine/godot?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/godotengine/godot."
          }
        }
      ]
    }
  ]
}
</script>
