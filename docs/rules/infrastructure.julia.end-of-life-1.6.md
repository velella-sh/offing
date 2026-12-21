---
title: "Julia 1.6 end of life — dates, impact, migration"
description: "Julia's release team declared the 1.6 line unmaintained when it announced Julia 1.10 as the new LTS."
layout: doc
permalink: "/rules/infrastructure.julia.end-of-life-1.6.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.julia.end-of-life-1.6.html"
image: "/assets/og/infrastructure.julia.end-of-life-1.6.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.julia.end-of-life-1.6.json"
---

# Julia 1.6 end of life

**End of life** as of 2024-10-08. Source: [Julia 1.11 and Julia 1.10 LTS announcement](https://discourse.julialang.org/t/julia-v1-11-0-has-been-released-and-v1-10-is-now-lts/121064.json).

Check a version:

```bash
offing check pkg:github/julialang/julia
```

Julia's release team declared the 1.6 line unmaintained when it announced Julia 1.10 as the new LTS.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:github/julialang/julia` |
| Affected versions | `vers:semver/>=1.6.0\|<1.7.0-0` |
| Date from the source | 2024-10-08 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@31, drafted by the `dev-tools` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.julia.end-of-life-1.6` |

## Sources

- [Julia 1.11 and Julia 1.10 LTS announcement](https://discourse.julialang.org/t/julia-v1-11-0-has-been-released-and-v1-10-is-now-lts/121064.json) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.julia.end-of-life-1.6`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.julia.end-of-life-1.6.html",
      "url": "https://velella.sh/offing/rules/infrastructure.julia.end-of-life-1.6.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.julia.end-of-life-1.6.html",
      "headline": "Julia 1.6 end of life — dates, impact, migration",
      "description": "Julia's release team declared the 1.6 line unmaintained when it announced Julia 1.10 as the new LTS.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Julia 1.6 end of life",
        "identifier": "pkg:github/julialang/julia"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Julia 1.11 and Julia 1.10 LTS announcement",
          "url": "https://discourse.julialang.org/t/julia-v1-11-0-has-been-released-and-v1-10-is-now-lts/121064.json"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.julia.end-of-life-1.6.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.julia.end-of-life-1.6.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/julialang/julia?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2024-10-08. Affected versions: vers:semver/>=1.6.0|\u003c1.7.0-0. Source: Julia 1.11 and Julia 1.10 LTS announcement (https://discourse.julialang.org/t/julia-v1-11-0-has-been-released-and-v1-10-is-now-lts/121064.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/julialang/julia?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/julialang/julia."
          }
        }
      ]
    }
  ]
}
</script>
