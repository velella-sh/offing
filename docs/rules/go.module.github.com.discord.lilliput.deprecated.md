---
title: "github.com/discord/lilliput is deprecated — dates, impact, migration"
description: "The latest github.com/discord/lilliput module declares: \"discord/lilliput is unmaintained as of October 2026. There will be no further releases, including for security fixes."
layout: doc
permalink: "/rules/go.module.github.com.discord.lilliput.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/go.module.github.com.discord.lilliput.deprecated.html"
image: "/assets/og/go.module.github.com.discord.lilliput.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.github.com.discord.lilliput.deprecated.json"
---

# github.com/discord/lilliput is deprecated

**Deprecated** as of 2026-10-14. Source: [github.com/discord/lilliput v1.5.1 go.mod](https://proxy.golang.org/github.com/discord/lilliput/@v/v1.5.1.mod).

Check a version:

```bash
offing check pkg:golang/github.com/discord/lilliput
```

The latest github.com/discord/lilliput module declares: "discord/lilliput is unmaintained as of October 2026. There will be no further releases, including for security fixes. See https://github.com/discord/lilliput/issues/303"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/github.com/discord/lilliput` |
| Affected versions | `vers:golang/*` |
| Date from the source | 2026-10-14 |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.github.com.discord.lilliput.deprecated` |

## Sources

- [github.com/discord/lilliput v1.5.1 go.mod](https://proxy.golang.org/github.com/discord/lilliput/@v/v1.5.1.mod) (accessed 2026-12-05)
- [Go module deprecation reference](https://go.dev/ref/mod#go-mod-file-module-deprecation) (accessed 2026-12-05)
- [Discord announcement: module deprecation and final release](https://github.com/discord/lilliput/issues/303) (accessed 2026-12-05)
- [Discord lilliput v1.5.1 release](https://github.com/discord/lilliput/releases/tag/v1.5.1) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep go.mod and go.sum consistent: after the change no package should still require github.com/discord/lilliput, directly or through a replace directive.
- github.com/discord/lilliput names no replacement module; pick a maintained alternative or accept the risk, and record the decision.

**Steps**

1. **Replace the deprecated module.** Replace the github.com/discord/lilliput requirement with a maintained alternative that fits how the project uses it, then run `go mod tidy`.
2. **Migrate imports and calls.** Update imports and calls of github.com/discord/lilliput in the reported files to the chosen alternative.

**Verification**

- `go build ./... && go test ./...`: Build and test every package without the deprecated module.
- `go mod tidy && git diff --exit-code go.mod go.sum`: Confirm go.mod and go.sum are tidy after the replacement.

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.github.com.discord.lilliput.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.github.com.discord.lilliput.deprecated.html",
      "url": "https://velella.sh/offing/rules/go.module.github.com.discord.lilliput.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.github.com.discord.lilliput.deprecated.html",
      "headline": "github.com/discord/lilliput is deprecated — dates, impact, migration",
      "description": "The latest github.com/discord/lilliput module declares: \"discord/lilliput is unmaintained as of October 2026. There will be no further releases, including for security fixes.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "github.com/discord/lilliput is deprecated",
        "identifier": "pkg:golang/github.com/discord/lilliput"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "github.com/discord/lilliput v1.5.1 go.mod",
          "url": "https://proxy.golang.org/github.com/discord/lilliput/@v/v1.5.1.mod"
        },
        {
          "@type": "CreativeWork",
          "name": "Go module deprecation reference",
          "url": "https://go.dev/ref/mod#go-mod-file-module-deprecation"
        },
        {
          "@type": "CreativeWork",
          "name": "Discord announcement: module deprecation and final release",
          "url": "https://github.com/discord/lilliput/issues/303"
        },
        {
          "@type": "CreativeWork",
          "name": "Discord lilliput v1.5.1 release",
          "url": "https://github.com/discord/lilliput/releases/tag/v1.5.1"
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
      "@id": "https://velella.sh/offing/rules/go.module.github.com.discord.lilliput.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.github.com.discord.lilliput.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/github.com/discord/lilliput?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2026-10-14. Affected versions: vers:golang/*. Source: github.com/discord/lilliput v1.5.1 go.mod (https://proxy.golang.org/github.com/discord/lilliput/@v/v1.5.1.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/github.com/discord/lilliput?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/github.com/discord/lilliput."
          }
        }
      ]
    }
  ]
}
</script>
