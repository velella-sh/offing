---
title: "The asynctimerchan GODEBUG setting is removed — dates, impact, migration"
description: "Go 1.27 removed asynctimerchan. Timer channels created by package time now always use synchronous behavior."
layout: doc
permalink: "/rules/go.godebug.asynctimerchan.removed.html"
canonical_url: "https://velella.sh/offing/rules/go.godebug.asynctimerchan.removed.html"
image: "/assets/og/go.godebug.asynctimerchan.removed.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/go.godebug.asynctimerchan.removed.json"
---

# The asynctimerchan GODEBUG setting is removed

**Removed** as of 2026-08-19. Replacement: Remove the setting and verify timer code with synchronous timer channels.. Source: [Go 1.27 release notes: Runtime](https://go.dev/doc/go1.27#runtime).

Check a version:

```bash
offing check pkg:generic/golang
```

Go 1.27 removed asynctimerchan. Timer channels created by package time now always use synchronous behavior.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `go` |
| Component | `pkg:generic/golang` |
| Affected versions | `vers:golang/>=1.27.0` |
| Date from the source | 2026-08-19 |
| Replacement | Remove the setting and verify timer code with synchronous timer channels. |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `go.godebug.asynctimerchan.removed` |

## Sources

- [Go 1.27 release notes: Runtime](https://go.dev/doc/go1.27#runtime) (accessed 2026-12-06)
- [Go runtime change removes the asynctimerchan GODEBUG setting](https://github.com/golang/go/blob/a5bc606a68917caf9bc21d2f090b3bdfef92aa42/src/internal/godebugs/table.go) (accessed 2026-12-05)
- [Go 1.27 release announcement](https://go.dev/blog/go1.27) (accessed 2026-12-05)

## Detected by

The [`go`](../detectors/go.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [The io/ioutil package is deprecated](go.api.io-ioutil.deprecated.html)
- [charm.land/bubbletea/v2 versions retracted by its author](go.module.charm.land.bubbletea.v2.retracted.html)
- [charm.land/lipgloss/v2 versions retracted by its author](go.module.charm.land.lipgloss.v2.retracted.html)
- [cloud.google.com/go/pubsub is deprecated](go.module.cloud.google.com.go.pubsub.deprecated.html)
- [cloud.google.com/go/spanner versions retracted by its author](go.module.cloud.google.com.go.spanner.retracted.html)
- [cloud.google.com/go/storage versions retracted by its author](go.module.cloud.google.com.go.storage.retracted.html)
- [connectrpc.com/connect versions retracted by its author](go.module.connectrpc.com.connect.retracted.html)
- [connectrpc.com/grpchealth versions retracted by its author](go.module.connectrpc.com.grpchealth.retracted.html)


## Data

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.godebug.asynctimerchan.removed`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.godebug.asynctimerchan.removed.html",
      "url": "https://velella.sh/offing/rules/go.godebug.asynctimerchan.removed.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.godebug.asynctimerchan.removed.html",
      "headline": "The asynctimerchan GODEBUG setting is removed — dates, impact, migration",
      "description": "Go 1.27 removed asynctimerchan. Timer channels created by package time now always use synchronous behavior.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "go",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "The asynctimerchan GODEBUG setting is removed",
        "identifier": "pkg:generic/golang"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Go 1.27 release notes: Runtime",
          "url": "https://go.dev/doc/go1.27#runtime"
        },
        {
          "@type": "CreativeWork",
          "name": "Go runtime change removes the asynctimerchan GODEBUG setting",
          "url": "https://github.com/golang/go/blob/a5bc606a68917caf9bc21d2f090b3bdfef92aa42/src/internal/godebugs/table.go"
        },
        {
          "@type": "CreativeWork",
          "name": "Go 1.27 release announcement",
          "url": "https://go.dev/blog/go1.27"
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
      "@id": "https://velella.sh/offing/rules/go.godebug.asynctimerchan.removed.html#faq",
      "url": "https://velella.sh/offing/rules/go.godebug.asynctimerchan.removed.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/golang?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2026-08-19. Affected versions: vers:golang/>=1.27.0. Source: Go 1.27 release notes: Runtime (https://go.dev/doc/go1.27#runtime)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/golang?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Remove the setting and verify timer code with synchronous timer channels."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/golang?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/golang."
          }
        }
      ]
    }
  ]
}
</script>
