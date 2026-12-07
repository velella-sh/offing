---
title: "System.Reactive.PlatformServices is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 1 listed stable version(s) of System.Reactive.PlatformServices as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.system-reactive-platformservices.a6a151af3f33.deprecated-6-1-0.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.system-reactive-platformservices.a6a151af3f33.deprecated-6-1-0.html"
image: "/assets/og/dotnet.package.system-reactive-platformservices.a6a151af3f33.deprecated-6-1-0.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.system-reactive-platformservices.a6a151af3f33.deprecated-6-1-0.json"
---

# System.Reactive.PlatformServices is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: System.Reactive. Source: [System.Reactive.PlatformServices NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/system.reactive.platformservices/index.json).

Check a version:

```bash
offing check pkg:nuget/System.Reactive.PlatformServices
```

NuGet marks 1 listed stable version(s) of System.Reactive.PlatformServices as deprecated (reasons: Legacy). The publisher's message: "System.Reactive.PlatformServices was designed to deal with issues that arose with Portable Class Libraries back in the early 2010s. (PCLs were deprecated in 2021.) From Rx's perspective, the main problem was differences in multithreading capabilities across different .NET runtimes, so this was the home of various schedulers, and also the 'platform enlightenment services' that enabled a single PCL to adapt to the capabilities of different runtimes. The fragmented landscape of .NET runtimes that made this necessary was addressed in .NET 5's 'one .NET' vision. Everything that used to be in this library is now in the main `System.Reactive` package."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/System.Reactive.PlatformServices` |
| Affected versions | `vers:nuget/6.1.0` |
| Date from the source | The source gives no day |
| Replacement | System.Reactive |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.system-reactive-platformservices.a6a151af3f33.deprecated-6-1-0` |

## Sources

- [System.Reactive.PlatformServices NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/system.reactive.platformservices/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.system-reactive-platformservices.a6a151af3f33.deprecated-6-1-0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.system-reactive-platformservices.a6a151af3f33.deprecated-6-1-0.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.system-reactive-platformservices.a6a151af3f33.deprecated-6-1-0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.system-reactive-platformservices.a6a151af3f33.deprecated-6-1-0.html",
      "headline": "System.Reactive.PlatformServices is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 1 listed stable version(s) of System.Reactive.PlatformServices as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "System.Reactive.PlatformServices is deprecated on NuGet",
        "identifier": "pkg:nuget/System.Reactive.PlatformServices"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "System.Reactive.PlatformServices NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/system.reactive.platformservices/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.system-reactive-platformservices.a6a151af3f33.deprecated-6-1-0.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.system-reactive-platformservices.a6a151af3f33.deprecated-6-1-0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/System.Reactive.PlatformServices?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/6.1.0. Source: System.Reactive.PlatformServices NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/system.reactive.platformservices/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/System.Reactive.PlatformServices?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "System.Reactive"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/System.Reactive.PlatformServices?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/System.Reactive.PlatformServices."
          }
        }
      ]
    }
  ]
}
</script>
