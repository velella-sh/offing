---
title: "github.com/tetratelabs/wazero versions retracted by its author — dates, impact, migration"
description: "v1.0.0-beta1: All the beta tags are retracted and replaced with \"pre\" to prevent users from accidentally upgrading into the broken beta 1.."
layout: doc
permalink: "/rules/go.module.github.com.tetratelabs.wazero.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.github.com.tetratelabs.wazero.retracted.html"
image: "/assets/og/go.module.github.com.tetratelabs.wazero.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.github.com.tetratelabs.wazero.retracted.json"
---

# github.com/tetratelabs/wazero versions retracted by its author

**Deprecated.** The source gives no day. Source: [github.com/tetratelabs/wazero v1.12.0 go.mod](https://proxy.golang.org/github.com/tetratelabs/wazero/@v/v1.12.0.mod).

Check a version:

```bash
offing check pkg:golang/github.com/tetratelabs/wazero
```

v1.0.0-beta1: All the beta tags are retracted and replaced with "pre" to prevent users from accidentally upgrading into the broken beta 1.. v1.0.0-beta.3: All the beta tags are retracted and replaced with "pre" to prevent users from accidentally upgrading into the broken beta 1.. v1.0.0-beta.2: All the beta tags are retracted and replaced with "pre" to prevent users from accidentally upgrading into the broken beta 1.. v1.0.0-beta.1: All the beta tags are retracted and replaced with "pre" to prevent users from accidentally upgrading into the broken beta 1..

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/github.com/tetratelabs/wazero` |
| Affected versions | `vers:golang/v1.0.0-beta.1\|v1.0.0-beta.2\|v1.0.0-beta.3\|v1.0.0-beta1` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.github.com.tetratelabs.wazero.retracted` |

## Sources

- [github.com/tetratelabs/wazero v1.12.0 go.mod](https://proxy.golang.org/github.com/tetratelabs/wazero/@v/v1.12.0.mod) (accessed 2026-12-05)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.github.com.tetratelabs.wazero.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.github.com.tetratelabs.wazero.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.github.com.tetratelabs.wazero.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.github.com.tetratelabs.wazero.retracted.html",
      "headline": "github.com/tetratelabs/wazero versions retracted by its author — dates, impact, migration",
      "description": "v1.0.0-beta1: All the beta tags are retracted and replaced with \"pre\" to prevent users from accidentally upgrading into the broken beta 1..",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "github.com/tetratelabs/wazero versions retracted by its author",
        "identifier": "pkg:golang/github.com/tetratelabs/wazero"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "github.com/tetratelabs/wazero v1.12.0 go.mod",
          "url": "https://proxy.golang.org/github.com/tetratelabs/wazero/@v/v1.12.0.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.github.com.tetratelabs.wazero.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.github.com.tetratelabs.wazero.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/github.com/tetratelabs/wazero?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/v1.0.0-beta.1|v1.0.0-beta.2|v1.0.0-beta.3|v1.0.0-beta1. Source: github.com/tetratelabs/wazero v1.12.0 go.mod (https://proxy.golang.org/github.com/tetratelabs/wazero/@v/v1.12.0.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/github.com/tetratelabs/wazero?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/github.com/tetratelabs/wazero."
          }
        }
      ]
    }
  ]
}
</script>
