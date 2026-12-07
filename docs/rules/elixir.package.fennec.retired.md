---
title: "fennec is retired on Hex — dates, impact, migration"
description: "Hex marks every published fennec release as retired with reason renamed, and the retirement message says the package was renamed to mongooseice."
layout: doc
permalink: "/rules/elixir.package.fennec.retired.html"
canonical_url: "https://velella.sh/offing/rules/elixir.package.fennec.retired.html"
image: "/assets/og/elixir.package.fennec.retired.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/elixir.package.fennec.retired.json"
---

# fennec is retired on Hex

**Deprecated.** The source gives no day. Replacement: mongooseice. Source: [fennec on Hex](https://hex.pm/packages/fennec).

Check a version:

```bash
offing check pkg:hex/fennec
```

Hex marks every published fennec release as retired with reason renamed, and the retirement message says the package was renamed to mongooseice.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `elixir` |
| Component | `pkg:hex/fennec` |
| Affected versions | `vers:semver/*` |
| Date from the source | The source gives no day |
| Replacement | mongooseice |
| Evidence last seen | 2026-10-26 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `elixir.package.fennec.retired` |

## Sources

- [fennec on Hex](https://hex.pm/packages/fennec) (accessed 2026-12-06)
- [mongooseice on Hex](https://hex.pm/packages/mongooseice) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve STUN/TURN configuration and call sites while moving from fennec to mongooseice.
- Keep mix.exs and mix.lock consistent after the replacement.

**Steps**

1. **Replace the dependency.** Remove {\:fennec, …} from mix.exs deps and add {\:mongooseice, …} at a maintained version, then run mix deps.get.
2. **Migrate fennec usages.** Update application and module references from Fennec to MongooseICE as the mongooseice package documents.

**Verification**

- `mix deps.get && mix deps | grep mongooseice`: Confirm mongooseice is resolved into the Mix dependency tree.
- `mix test`: Run the Mix test suite with the replacement package.

## Detected by

The `elixir` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [Erlang/OTP 23 no longer receives security updates](elixir.erlang.eol-23.html)
- [Erlang/OTP 24 no longer receives security updates](elixir.erlang.eol-24.html)
- [Erlang/OTP 25 no longer receives security updates](elixir.erlang.eol-25.html)
- [Erlang/OTP 26 no longer receives security updates](elixir.erlang.eol-26.html)
- [Elixir 1.14 no longer receives security updates](elixir.runtime.eol-1.14.html)
- [Elixir 1.15 no longer receives security updates](elixir.runtime.eol-1.15.html)


## Data

This page is generated from [`registry/elixir.json`](https://github.com/velella-sh/offing/blob/main/registry/elixir.json), rule `elixir.package.fennec.retired`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/elixir.package.fennec.retired.html",
      "url": "https://velella.sh/offing/rules/elixir.package.fennec.retired.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/elixir.package.fennec.retired.html",
      "headline": "fennec is retired on Hex — dates, impact, migration",
      "description": "Hex marks every published fennec release as retired with reason renamed, and the retirement message says the package was renamed to mongooseice.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "elixir",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "fennec is retired on Hex",
        "identifier": "pkg:hex/fennec"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "fennec on Hex",
          "url": "https://hex.pm/packages/fennec"
        },
        {
          "@type": "CreativeWork",
          "name": "mongooseice on Hex",
          "url": "https://hex.pm/packages/mongooseice"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/elixir.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/elixir.package.fennec.retired.html#faq",
      "url": "https://velella.sh/offing/rules/elixir.package.fennec.retired.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:hex/fennec?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:semver/*. Source: fennec on Hex (https://hex.pm/packages/fennec)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:hex/fennec?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "mongooseice"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:hex/fennec?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:hex/fennec."
          }
        }
      ]
    }
  ]
}
</script>
