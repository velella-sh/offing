---
title: "Lua 5.3 end of life — dates, impact, migration"
description: "Lua's version archive explicitly closes the 5.3 line to further releases. It gives no separate retirement date."
layout: doc
permalink: "/rules/infrastructure.lua.end-of-life-5.3.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.lua.end-of-life-5.3.html"
image: "/assets/og/infrastructure.lua.end-of-life-5.3.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.lua.end-of-life-5.3.json"
---

# Lua 5.3 end of life

**End of life.** The source gives no day. Source: [Lua version history](https://www.lua.org/versions.html).

Check a version:

```bash
offing check pkg:generic/lua
```

Lua's version archive explicitly closes the 5.3 line to further releases. It gives no separate retirement date.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/lua` |
| Affected versions | `vers:semver/>=5.3.0\|<5.4.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@31, drafted by the `dev-tools` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.lua.end-of-life-5.3` |

## Sources

- [Lua version history](https://www.lua.org/versions.html) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Lua 3.2 end of life](infrastructure.lua.end-of-life-3.2.html)
- [Lua 4.0 end of life](infrastructure.lua.end-of-life-4.0.html)
- [Lua 5.0 end of life](infrastructure.lua.end-of-life-5.0.html)
- [Lua 5.1 end of life](infrastructure.lua.end-of-life-5.1.html)
- [Lua 5.2 end of life](infrastructure.lua.end-of-life-5.2.html)
- [Lua 5.4 end of life](infrastructure.lua.end-of-life-5.4.html)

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.lua.end-of-life-5.3`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.lua.end-of-life-5.3.html",
      "url": "https://velella.sh/offing/rules/infrastructure.lua.end-of-life-5.3.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.lua.end-of-life-5.3.html",
      "headline": "Lua 5.3 end of life — dates, impact, migration",
      "description": "Lua's version archive explicitly closes the 5.3 line to further releases. It gives no separate retirement date.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Lua 5.3 end of life",
        "identifier": "pkg:generic/lua"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Lua version history",
          "url": "https://www.lua.org/versions.html"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.lua.end-of-life-5.3.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.lua.end-of-life-5.3.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/lua?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:semver/>=5.3.0|\u003c5.4.0-0. Source: Lua version history (https://www.lua.org/versions.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/lua?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/lua."
          }
        }
      ]
    }
  ]
}
</script>
