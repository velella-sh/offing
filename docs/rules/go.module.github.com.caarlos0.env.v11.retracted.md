---
title: "github.com/caarlos0/env/v11 versions retracted by its author — dates, impact, migration"
description: "v11.0.1: v11.0.1 accidentally introduced a breaking change regarding the behavior of nil pointers. You can now chose to auto-initialize them by setting the `init` tag option.."
layout: doc
permalink: "/rules/go.module.github.com.caarlos0.env.v11.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.github.com.caarlos0.env.v11.retracted.html"
image: "/assets/og/go.module.github.com.caarlos0.env.v11.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.github.com.caarlos0.env.v11.retracted.json"
---

# github.com/caarlos0/env/v11 versions retracted by its author

**Deprecated.** The source gives no day. Source: [github.com/caarlos0/env/v11 v11.4.2 go.mod](https://proxy.golang.org/github.com/caarlos0/env/v11/@v/v11.4.2.mod).

Check a version:

```bash
offing check pkg:golang/github.com/caarlos0/env/v11
```

v11.0.1: v11.0.1 accidentally introduced a breaking change regarding the behavior of nil pointers. You can now chose to auto-initialize them by setting the `init` tag option.. v11.2.0: v11.2.0 accidentally introduced a breaking change regarding the behavior of nil slices of complex types.. v11.3.0: v11.3.0 merges OS environment variables with environments set with Options instead of overriding them..

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/github.com/caarlos0/env/v11` |
| Affected versions | `vers:golang/v11.0.1\|v11.2.0\|v11.3.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.github.com.caarlos0.env.v11.retracted` |

## Sources

- [github.com/caarlos0/env/v11 v11.4.2 go.mod](https://proxy.golang.org/github.com/caarlos0/env/v11/@v/v11.4.2.mod) (accessed 2026-12-05)

## Detected by

The [`go`](../detectors/go.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [The io/ioutil package is deprecated](go.api.io-ioutil.deprecated.html)
- [The asynctimerchan GODEBUG setting is removed](go.godebug.asynctimerchan.removed.html)
- [charm.land/bubbletea/v2 versions retracted by its author](go.module.charm.land.bubbletea.v2.retracted.html)
- [charm.land/lipgloss/v2 versions retracted by its author](go.module.charm.land.lipgloss.v2.retracted.html)
- [cloud.google.com/go/pubsub is deprecated](go.module.cloud.google.com.go.pubsub.deprecated.html)
- [cloud.google.com/go/spanner versions retracted by its author](go.module.cloud.google.com.go.spanner.retracted.html)
- [cloud.google.com/go/storage versions retracted by its author](go.module.cloud.google.com.go.storage.retracted.html)
- [connectrpc.com/connect versions retracted by its author](go.module.connectrpc.com.connect.retracted.html)


## Data

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.github.com.caarlos0.env.v11.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.github.com.caarlos0.env.v11.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.github.com.caarlos0.env.v11.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.github.com.caarlos0.env.v11.retracted.html",
      "headline": "github.com/caarlos0/env/v11 versions retracted by its author — dates, impact, migration",
      "description": "v11.0.1: v11.0.1 accidentally introduced a breaking change regarding the behavior of nil pointers. You can now chose to auto-initialize them by setting the `init` tag option..",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "github.com/caarlos0/env/v11 versions retracted by its author",
        "identifier": "pkg:golang/github.com/caarlos0/env/v11"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "github.com/caarlos0/env/v11 v11.4.2 go.mod",
          "url": "https://proxy.golang.org/github.com/caarlos0/env/v11/@v/v11.4.2.mod"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/go.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/go.module.github.com.caarlos0.env.v11.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.github.com.caarlos0.env.v11.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/github.com/caarlos0/env/v11?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/v11.0.1|v11.2.0|v11.3.0. Source: github.com/caarlos0/env/v11 v11.4.2 go.mod (https://proxy.golang.org/github.com/caarlos0/env/v11/@v/v11.4.2.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/github.com/caarlos0/env/v11?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/github.com/caarlos0/env/v11."
          }
        }
      ]
    }
  ]
}
</script>
