---
title: "github.com/mdlayher/netlink versions retracted by its author — dates, impact, migration"
description: "v1.11.1: contains a bug where `netlink.Conn.Receive` blocks concurrent calls to `netlink.Conn.Send` when blocking in `recvmsg`.."
layout: doc
permalink: "/rules/go.module.github.com.mdlayher.netlink.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.github.com.mdlayher.netlink.retracted.html"
image: "/assets/og/go.module.github.com.mdlayher.netlink.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.github.com.mdlayher.netlink.retracted.json"
---

# github.com/mdlayher/netlink versions retracted by its author

**Deprecated.** The source gives no day. Source: [github.com/mdlayher/netlink v1.11.2 go.mod](https://proxy.golang.org/github.com/mdlayher/netlink/@v/v1.11.2.mod).

Check a version:

```bash
offing check pkg:golang/github.com/mdlayher/netlink
```

v1.11.1: contains a bug where `netlink.Conn.Receive` blocks concurrent calls to `netlink.Conn.Send` when blocking in `recvmsg`.. v1.11.0: contains a bug where `netlink.Conn.Receive` and `netlink.Conn.ReceiveIter` reject valid netlink messages whose header length is not aligned.. v1.10.0: contains a critical bug where `netlink.Conn.Receive` and `netlink.Conn.ReceiveIter` would panic if the received message was unaligned..

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/github.com/mdlayher/netlink` |
| Affected versions | `vers:golang/v1.10.0\|v1.11.0\|v1.11.1` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.github.com.mdlayher.netlink.retracted` |

## Sources

- [github.com/mdlayher/netlink v1.11.2 go.mod](https://proxy.golang.org/github.com/mdlayher/netlink/@v/v1.11.2.mod) (accessed 2026-12-05)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.github.com.mdlayher.netlink.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.github.com.mdlayher.netlink.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.github.com.mdlayher.netlink.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.github.com.mdlayher.netlink.retracted.html",
      "headline": "github.com/mdlayher/netlink versions retracted by its author — dates, impact, migration",
      "description": "v1.11.1: contains a bug where `netlink.Conn.Receive` blocks concurrent calls to `netlink.Conn.Send` when blocking in `recvmsg`..",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "github.com/mdlayher/netlink versions retracted by its author",
        "identifier": "pkg:golang/github.com/mdlayher/netlink"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "github.com/mdlayher/netlink v1.11.2 go.mod",
          "url": "https://proxy.golang.org/github.com/mdlayher/netlink/@v/v1.11.2.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.github.com.mdlayher.netlink.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.github.com.mdlayher.netlink.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/github.com/mdlayher/netlink?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/v1.10.0|v1.11.0|v1.11.1. Source: github.com/mdlayher/netlink v1.11.2 go.mod (https://proxy.golang.org/github.com/mdlayher/netlink/@v/v1.11.2.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/github.com/mdlayher/netlink?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/github.com/mdlayher/netlink."
          }
        }
      ]
    }
  ]
}
</script>
