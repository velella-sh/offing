---
title: "go.yaml.in/yaml/v3 versions retracted by its author — dates, impact, migration"
description: "v3.0.0 through v3.0.1: these tags come from gopkg.in/yaml.v3 they cannot be installed from go.yaml.in/yaml/v3 as it doesn't match so they are invalid and are retracted."
layout: doc
permalink: "/rules/go.module.go.yaml.in.yaml.v3.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.go.yaml.in.yaml.v3.retracted.html"
image: "/assets/og/go.module.go.yaml.in.yaml.v3.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.go.yaml.in.yaml.v3.retracted.json"
---

# go.yaml.in/yaml/v3 versions retracted by its author

**Deprecated.** The source gives no day. Source: [go.yaml.in/yaml/v3 v3.0.6 go.mod](https://proxy.golang.org/go.yaml.in/yaml/v3/@v/v3.0.6.mod).

Check a version:

```bash
offing check pkg:golang/go.yaml.in/yaml/v3
```

v3.0.0 through v3.0.1: these tags come from gopkg.in/yaml.v3 they cannot be installed from go.yaml.in/yaml/v3 as it doesn't match so they are invalid and are retracted. v3.0.2 is the first one with go.yaml.in/yaml/v3 module..

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/go.yaml.in/yaml/v3` |
| Affected versions | `vers:golang/>=v3.0.0\|<=v3.0.1` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.go.yaml.in.yaml.v3.retracted` |

## Sources

- [go.yaml.in/yaml/v3 v3.0.6 go.mod](https://proxy.golang.org/go.yaml.in/yaml/v3/@v/v3.0.6.mod) (accessed 2026-12-05)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.go.yaml.in.yaml.v3.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.go.yaml.in.yaml.v3.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.go.yaml.in.yaml.v3.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.go.yaml.in.yaml.v3.retracted.html",
      "headline": "go.yaml.in/yaml/v3 versions retracted by its author — dates, impact, migration",
      "description": "v3.0.0 through v3.0.1: these tags come from gopkg.in/yaml.v3 they cannot be installed from go.yaml.in/yaml/v3 as it doesn't match so they are invalid and are retracted.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "go.yaml.in/yaml/v3 versions retracted by its author",
        "identifier": "pkg:golang/go.yaml.in/yaml/v3"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "go.yaml.in/yaml/v3 v3.0.6 go.mod",
          "url": "https://proxy.golang.org/go.yaml.in/yaml/v3/@v/v3.0.6.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.go.yaml.in.yaml.v3.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.go.yaml.in.yaml.v3.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/go.yaml.in/yaml/v3?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/>=v3.0.0|\u003c=v3.0.1. Source: go.yaml.in/yaml/v3 v3.0.6 go.mod (https://proxy.golang.org/go.yaml.in/yaml/v3/@v/v3.0.6.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/go.yaml.in/yaml/v3?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/go.yaml.in/yaml/v3."
          }
        }
      ]
    }
  ]
}
</script>
