---
title: "Akka is deprecated on NuGet (>=1.5.35|<=1.5.36) — dates, impact, migration"
description: "NuGet marks 2 listed stable versions of Akka as deprecated (reason: Other). The publisher's message: \"Akka.NET v1.5.35 and 36 created some DLL hell issues with the Microsoft BCL for Akka.NET plugins…"
layout: doc
permalink: "/rules/dotnet.package.akka.deprecated-1-5-35.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.akka.deprecated-1-5-35.html"
image: "/assets/og/dotnet.package.akka.deprecated-1-5-35.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/dotnet.package.akka.deprecated-1-5-35.json"
---

# Akka is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Akka. Source: [Akka NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/akka/page/1.5.6/1.5.61.json).

Check a version:

```bash
offing check pkg:nuget/Akka
```

NuGet marks 2 listed stable versions of Akka as deprecated (reason: Other). The publisher's message: "Akka.NET v1.5.35 and 36 created some DLL hell issues with the Microsoft BCL for Akka.NET plugins that were not dual-targeted to .NET 6 and as a result are not suitable for production use. Please upgrade to Akka.NET v1.5.37."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Akka` |
| Affected versions | `vers:nuget/>=1.5.35\|<=1.5.36` |
| Date from the source | The source gives no day |
| Replacement | Akka |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `dotnet-2` importer |
| Review due | 2027-03-19 (90 days after the last review) |
| Rule ID | `dotnet.package.akka.deprecated-1-5-35` |

## Sources

- [Akka NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/akka/page/1.5.6/1.5.61.json) (accessed 2026-12-19)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Akka is deprecated on NuGet](dotnet.package.akka.deprecated-1-5-29.html)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.akka.deprecated-1-5-35`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.akka.deprecated-1-5-35.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.akka.deprecated-1-5-35.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.akka.deprecated-1-5-35.html",
      "headline": "Akka is deprecated on NuGet (>=1.5.35|\u003c=1.5.36) — dates, impact, migration",
      "description": "NuGet marks 2 listed stable versions of Akka as deprecated (reason: Other). The publisher's message: \"Akka.NET v1.5.35 and 36 created some DLL hell issues with the Microsoft BCL for Akka.NET plugins…",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Akka is deprecated on NuGet",
        "identifier": "pkg:nuget/Akka"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Akka NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/akka/page/1.5.6/1.5.61.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.akka.deprecated-1-5-35.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.akka.deprecated-1-5-35.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Akka?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.5.35|\u003c=1.5.36. Source: Akka NuGet registration page (https://api.nuget.org/v3/registration5-gz-semver2/akka/page/1.5.6/1.5.61.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Akka?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Akka"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Akka?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Akka."
          }
        }
      ]
    }
  ]
}
</script>
