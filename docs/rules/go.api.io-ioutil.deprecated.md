---
title: "The io/ioutil package is deprecated — dates, impact, migration"
description: "Go 1.16 deprecated io/ioutil. The package remains available, and Go lists replacement exports in io and os."
layout: doc
permalink: "/rules/go.api.io-ioutil.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/go.api.io-ioutil.deprecated.html"
image: "/assets/og/go.api.io-ioutil.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/go.api.io-ioutil.deprecated.json"
---

# The io/ioutil package is deprecated

**Deprecated** as of 2021-02-16. Replacement: Use the corresponding io or os function listed in the Go 1.16 release notes.. Source: [Go 1.16 release notes: Deprecation of io/ioutil](https://go.dev/doc/go1.16#ioutil).

Check a version:

```bash
offing check pkg:generic/golang
```

Go 1.16 deprecated io/ioutil. The package remains available, and Go lists replacement exports in io and os.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:generic/golang` |
| Affected versions | `vers:golang/>=1.16.0` |
| Date from the source | 2021-02-16 |
| Replacement | Use the corresponding io or os function listed in the Go 1.16 release notes. |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `go.api.io-ioutil.deprecated` |

## Sources

- [Go 1.16 release notes: Deprecation of io/ioutil](https://go.dev/doc/go1.16#ioutil) (accessed 2026-12-06)
- [Go 1.16 implementation documents the io/ioutil replacements](https://github.com/golang/go/blob/go1.16/src/io/ioutil/ioutil.go) (accessed 2026-12-05)
- [Go 1.16 release announcement](https://go.dev/blog/go1.16) (accessed 2026-12-05)

## Detected by

The [`go`](../detectors/go.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [The asynctimerchan GODEBUG setting is removed](go.godebug.asynctimerchan.removed.html)
- [charm.land/bubbletea/v2 versions retracted by its author](go.module.charm.land.bubbletea.v2.retracted.html)
- [charm.land/lipgloss/v2 versions retracted by its author](go.module.charm.land.lipgloss.v2.retracted.html)
- [cloud.google.com/go/pubsub is deprecated](go.module.cloud.google.com.go.pubsub.deprecated.html)
- [cloud.google.com/go/spanner versions retracted by its author](go.module.cloud.google.com.go.spanner.retracted.html)
- [cloud.google.com/go/storage versions retracted by its author](go.module.cloud.google.com.go.storage.retracted.html)
- [connectrpc.com/connect versions retracted by its author](go.module.connectrpc.com.connect.retracted.html)
- [connectrpc.com/grpchealth versions retracted by its author](go.module.connectrpc.com.grpchealth.retracted.html)


## Data

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.api.io-ioutil.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.api.io-ioutil.deprecated.html",
      "url": "https://velella.sh/offing/rules/go.api.io-ioutil.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.api.io-ioutil.deprecated.html",
      "headline": "The io/ioutil package is deprecated — dates, impact, migration",
      "description": "Go 1.16 deprecated io/ioutil. The package remains available, and Go lists replacement exports in io and os.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "The io/ioutil package is deprecated",
        "identifier": "pkg:generic/golang"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Go 1.16 release notes: Deprecation of io/ioutil",
          "url": "https://go.dev/doc/go1.16#ioutil"
        },
        {
          "@type": "CreativeWork",
          "name": "Go 1.16 implementation documents the io/ioutil replacements",
          "url": "https://github.com/golang/go/blob/go1.16/src/io/ioutil/ioutil.go"
        },
        {
          "@type": "CreativeWork",
          "name": "Go 1.16 release announcement",
          "url": "https://go.dev/blog/go1.16"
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
      "@id": "https://velella.sh/offing/rules/go.api.io-ioutil.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/go.api.io-ioutil.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/golang?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2021-02-16. Affected versions: vers:golang/>=1.16.0. Source: Go 1.16 release notes: Deprecation of io/ioutil (https://go.dev/doc/go1.16#ioutil)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/golang?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Use the corresponding io or os function listed in the Go 1.16 release notes."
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
