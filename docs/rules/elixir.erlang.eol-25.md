---
title: "Erlang/OTP 25 no longer receives security updates — dates, impact, migration"
description: "Erlang/OTP supports the last three major releases with security updates. OTP 25 left that window when OTP 28 shipped on 2025-05-21, so the release no longer receives security updates from the…"
layout: doc
permalink: "/rules/elixir.erlang.eol-25.html"
canonical_url: "https://velella.sh/offing/rules/elixir.erlang.eol-25.html"
image: "/assets/og/elixir.erlang.eol-25.svg"
review_date: "2026-12-07"
last_modified_at: "2026-12-07"
json_twin: "/rules/elixir.erlang.eol-25.json"
---

# Erlang/OTP 25 no longer receives security updates

**End of life** as of 2025-05-21. Replacement: Erlang/OTP 27 or later. Source: [Erlang/OTP security policy](https://github.com/erlang/otp/security/policy).

Check a version:

```bash
offing check pkg:github/erlang/otp
```

Erlang/OTP supports the last three major releases with security updates. OTP 25 left that window when OTP 28 shipped on 2025-05-21, so the release no longer receives security updates from the Erlang/OTP project.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `elixir` |
| Component | `pkg:github/erlang/otp` |
| Affected versions | `vers:semver/>=25.0.0\|<26.0.0` |
| Date from the source | 2025-05-21 |
| Replacement | Erlang/OTP 27 or later |
| Evidence last seen | 2026-10-26 |
| Reviewed | 2026-12-07 by antigravity-agent |
| Review due | 2027-03-07 (90 days after the last review) |
| Rule ID | `elixir.erlang.eol-25` |

## Sources

- [Erlang/OTP security policy](https://github.com/erlang/otp/security/policy) (accessed 2026-11-28)
- [OTP 28.0 release](https://github.com/erlang/otp/releases/tag/OTP-28.0) (accessed 2026-11-28)
- [Erlang/OTP news](https://www.erlang.org/news) (accessed 2026-12-07)

## Migration

**Constraints**

- Keep .tool-versions erlang pins, asdf elixir …-otp-N suffixes, CI setup-beam OTP versions, and container images on one supported OTP release that the project's Elixir supports.
- Confirm Mix dependencies and NIFs build on the target OTP and recompile after changing the runtime.

**Steps**

1. **Raise the Erlang/OTP version.** Change the reported declaration from OTP 25 to a supported release (see the replacement), using the project's existing version manager.
2. **Align other OTP version surfaces.** Update .tool-versions, asdf elixir …-otp-N pins, CI setup-beam OTP versions, and Dockerfile erlang images so they agree.

**Verification**

- `erl -eval 'erlang:display(erlang:system_info(otp_release)), halt().' -noshell`: Confirm the active OTP release is the intended major.
- `mix deps.get && mix compile`: Re-resolve dependencies and compile on the new OTP.
- `mix test`: Run the Mix test suite on the new OTP.

## Detected by

The `elixir` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Erlang/OTP 23 no longer receives security updates](elixir.erlang.eol-23.html)
- [Erlang/OTP 24 no longer receives security updates](elixir.erlang.eol-24.html)
- [Erlang/OTP 26 no longer receives security updates](elixir.erlang.eol-26.html)

### Same ecosystem

- [fennec is retired on Hex](elixir.package.fennec.retired.html)
- [Elixir 1.14 no longer receives security updates](elixir.runtime.eol-1.14.html)
- [Elixir 1.15 no longer receives security updates](elixir.runtime.eol-1.15.html)


## Data

This page is generated from [`registry/elixir.json`](https://github.com/velella-sh/offing/blob/main/registry/elixir.json), rule `elixir.erlang.eol-25`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/elixir.erlang.eol-25.html",
      "url": "https://velella.sh/offing/rules/elixir.erlang.eol-25.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/elixir.erlang.eol-25.html",
      "headline": "Erlang/OTP 25 no longer receives security updates — dates, impact, migration",
      "description": "Erlang/OTP supports the last three major releases with security updates. OTP 25 left that window when OTP 28 shipped on 2025-05-21, so the release no longer receives security updates from the…",
      "inLanguage": "en",
      "dateModified": "2026-12-07",
      "keywords": [
        "end-of-life",
        "elixir",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Erlang/OTP 25 no longer receives security updates",
        "identifier": "pkg:github/erlang/otp"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Erlang/OTP security policy",
          "url": "https://github.com/erlang/otp/security/policy"
        },
        {
          "@type": "CreativeWork",
          "name": "OTP 28.0 release",
          "url": "https://github.com/erlang/otp/releases/tag/OTP-28.0"
        },
        {
          "@type": "CreativeWork",
          "name": "Erlang/OTP news",
          "url": "https://www.erlang.org/news"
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
      "@id": "https://velella.sh/offing/rules/elixir.erlang.eol-25.html#faq",
      "url": "https://velella.sh/offing/rules/elixir.erlang.eol-25.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/erlang/otp?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2025-05-21. Affected versions: vers:semver/>=25.0.0|\u003c26.0.0. Source: Erlang/OTP security policy (https://github.com/erlang/otp/security/policy)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/erlang/otp?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Erlang/OTP 27 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/erlang/otp?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/erlang/otp."
          }
        }
      ]
    }
  ]
}
</script>
