---
title: "Sentry.PlatformAbstractions is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 3 listed stable version(s) of Sentry.PlatformAbstractions as deprecated (reasons: Legacy). The publisher's message: \"This package is now redundant."
layout: doc
permalink: "/rules/dotnet.package.sentry-platformabstractions.cbcc7a3b4776.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.sentry-platformabstractions.cbcc7a3b4776.deprecated.html"
image: "/assets/og/dotnet.package.sentry-platformabstractions.cbcc7a3b4776.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.sentry-platformabstractions.cbcc7a3b4776.deprecated.json"
---

# Sentry.PlatformAbstractions is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Sentry. Source: [Sentry.PlatformAbstractions NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/sentry.platformabstractions/index.json).

Check a version:

```bash
offing check pkg:nuget/Sentry.PlatformAbstractions
```

NuGet marks 3 listed stable version(s) of Sentry.PlatformAbstractions as deprecated (reasons: Legacy). The publisher's message: "This package is now redundant. The types in this package are part of the Sentry package since version 3.0.0."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Sentry.PlatformAbstractions` |
| Affected versions | `vers:nuget/>=1.0.0\|<=1.1.1` |
| Date from the source | The source gives no day |
| Replacement | Sentry |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.sentry-platformabstractions.cbcc7a3b4776.deprecated` |

## Sources

- [Sentry.PlatformAbstractions NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/sentry.platformabstractions/index.json) (accessed 2026-12-05)
- [Sentry NuGet registration for the replacement release](https://api.nuget.org/v3/registration5-gz-semver2/sentry/page/6.11.1/14.12.1-dump1.json) (accessed 2026-12-05)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.sentry-platformabstractions.cbcc7a3b4776.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.sentry-platformabstractions.cbcc7a3b4776.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.sentry-platformabstractions.cbcc7a3b4776.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.sentry-platformabstractions.cbcc7a3b4776.deprecated.html",
      "headline": "Sentry.PlatformAbstractions is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 3 listed stable version(s) of Sentry.PlatformAbstractions as deprecated (reasons: Legacy). The publisher's message: \"This package is now redundant.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Sentry.PlatformAbstractions is deprecated on NuGet",
        "identifier": "pkg:nuget/Sentry.PlatformAbstractions"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Sentry.PlatformAbstractions NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/sentry.platformabstractions/index.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Sentry NuGet registration for the replacement release",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/sentry/page/6.11.1/14.12.1-dump1.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.sentry-platformabstractions.cbcc7a3b4776.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.sentry-platformabstractions.cbcc7a3b4776.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Sentry.PlatformAbstractions?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.0|\u003c=1.1.1. Source: Sentry.PlatformAbstractions NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/sentry.platformabstractions/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Sentry.PlatformAbstractions?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Sentry"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Sentry.PlatformAbstractions?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Sentry.PlatformAbstractions."
          }
        }
      ]
    }
  ]
}
</script>
