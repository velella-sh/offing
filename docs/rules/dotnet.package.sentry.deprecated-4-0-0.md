---
title: "Sentry is deprecated on NuGet (>=4.0.0|<=4.7.0) — dates, impact, migration"
description: "NuGet marks 15 listed stable version(s) of Sentry as deprecated (reasons: Other). The publisher's message: \"Please update at least to version 4.8.0 which contains a fix for a memory leak affecting…"
layout: doc
permalink: "/rules/dotnet.package.sentry.deprecated-4-0-0.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.sentry.deprecated-4-0-0.html"
image: "/assets/og/dotnet.package.sentry.deprecated-4-0-0.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.sentry.deprecated-4-0-0.json"
---

# Sentry is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Sentry. Source: [Sentry NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/sentry/page/3.27.1/4.12.1-segv1.json).

Check a version:

```bash
offing check pkg:nuget/Sentry
```

NuGet marks 15 listed stable version(s) of Sentry as deprecated (reasons: Other). The publisher's message: "Please update at least to version 4.8.0 which contains a fix for a memory leak affecting tracing"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Sentry` |
| Affected versions | `vers:nuget/>=4.0.0\|<=4.7.0` |
| Date from the source | The source gives no day |
| Replacement | Sentry |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.sentry.deprecated-4-0-0` |

## Sources

- [Sentry NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/sentry/page/3.27.1/4.12.1-segv1.json) (accessed 2026-12-05)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Sentry is deprecated on NuGet](dotnet.package.sentry.deprecated-3-35-0.html)

### Same ecosystem

- [BinaryFormatter serialization methods are obsolete](dotnet.api.binaryformatter.deprecated.html)
- [The in-box BinaryFormatter implementation is removed](dotnet.api.binaryformatter.removed.html)
- [Entity Framework 6.0 is unsupported](dotnet.ef6-6.0.html)
- [Entity Framework 6.1 is unsupported](dotnet.ef6-6.1.html)
- [Entity Framework 6.2 is unsupported](dotnet.ef6-6.2.html)
- [Entity Framework 6.3 is unsupported](dotnet.ef6-6.3.html)
- [Entity Framework 6.4 is unsupported](dotnet.ef6-6.4.html)
- [ABCpdf is deprecated on NuGet](dotnet.package.abcpdf.deprecated-12-5-0.html)


## Data

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.sentry.deprecated-4-0-0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.sentry.deprecated-4-0-0.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.sentry.deprecated-4-0-0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.sentry.deprecated-4-0-0.html",
      "headline": "Sentry is deprecated on NuGet (>=4.0.0|\u003c=4.7.0) — dates, impact, migration",
      "description": "NuGet marks 15 listed stable version(s) of Sentry as deprecated (reasons: Other). The publisher's message: \"Please update at least to version 4.8.0 which contains a fix for a memory leak affecting…",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Sentry is deprecated on NuGet",
        "identifier": "pkg:nuget/Sentry"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Sentry NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/sentry/page/3.27.1/4.12.1-segv1.json"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/dotnet.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/dotnet.package.sentry.deprecated-4-0-0.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.sentry.deprecated-4-0-0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Sentry?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=4.0.0|\u003c=4.7.0. Source: Sentry NuGet registration page (https://api.nuget.org/v3/registration5-gz-semver2/sentry/page/3.27.1/4.12.1-segv1.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Sentry?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Sentry"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Sentry?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Sentry."
          }
        }
      ]
    }
  ]
}
</script>
