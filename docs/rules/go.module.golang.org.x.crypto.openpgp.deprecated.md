---
title: "golang.org/x/crypto/openpgp is deprecated — dates, impact, migration"
description: "The latest golang.org/x/crypto/openpgp module declares: \"the module is unmaintained, unsafe by design, and has known security issues\""
layout: doc
permalink: "/rules/go.module.golang.org.x.crypto.openpgp.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/go.module.golang.org.x.crypto.openpgp.deprecated.html"
image: "/assets/og/go.module.golang.org.x.crypto.openpgp.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.golang.org.x.crypto.openpgp.deprecated.json"
---

# golang.org/x/crypto/openpgp is deprecated

**Deprecated.** The source gives no day. Source: [golang.org/x/crypto/openpgp v0.1.0-deprecated go.mod](https://proxy.golang.org/golang.org/x/crypto/openpgp/@v/v0.1.0-deprecated.mod).

Check a version:

```bash
offing check pkg:golang/golang.org/x/crypto/openpgp
```

The latest golang.org/x/crypto/openpgp module declares: "the module is unmaintained, unsafe by design, and has known security issues"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/golang.org/x/crypto/openpgp` |
| Affected versions | `vers:golang/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.golang.org.x.crypto.openpgp.deprecated` |

## Sources

- [golang.org/x/crypto/openpgp v0.1.0-deprecated go.mod](https://proxy.golang.org/golang.org/x/crypto/openpgp/@v/v0.1.0-deprecated.mod) (accessed 2026-12-05)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.golang.org.x.crypto.openpgp.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.golang.org.x.crypto.openpgp.deprecated.html",
      "url": "https://velella.sh/offing/rules/go.module.golang.org.x.crypto.openpgp.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.golang.org.x.crypto.openpgp.deprecated.html",
      "headline": "golang.org/x/crypto/openpgp is deprecated — dates, impact, migration",
      "description": "The latest golang.org/x/crypto/openpgp module declares: \"the module is unmaintained, unsafe by design, and has known security issues\"",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "golang.org/x/crypto/openpgp is deprecated",
        "identifier": "pkg:golang/golang.org/x/crypto/openpgp"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "golang.org/x/crypto/openpgp v0.1.0-deprecated go.mod",
          "url": "https://proxy.golang.org/golang.org/x/crypto/openpgp/@v/v0.1.0-deprecated.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.golang.org.x.crypto.openpgp.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.golang.org.x.crypto.openpgp.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/golang.org/x/crypto/openpgp?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/*. Source: golang.org/x/crypto/openpgp v0.1.0-deprecated go.mod (https://proxy.golang.org/golang.org/x/crypto/openpgp/@v/v0.1.0-deprecated.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/golang.org/x/crypto/openpgp?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/golang.org/x/crypto/openpgp."
          }
        }
      ]
    }
  ]
}
</script>
