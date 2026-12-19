---
title: "CSharpFunctionalExtensions is deprecated on NuGet (1.0.1) — dates, impact, migration"
description: "NuGet marks 1 listed stable version(s) of CSharpFunctionalExtensions as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.csharpfunctionalextensions.deprecated-1-0-1.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.csharpfunctionalextensions.deprecated-1-0-1.html"
image: "/assets/og/dotnet.package.csharpfunctionalextensions.deprecated-1-0-1.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/dotnet.package.csharpfunctionalextensions.deprecated-1-0-1.json"
---

# CSharpFunctionalExtensions is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [CSharpFunctionalExtensions NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/csharpfunctionalextensions/page/1.0.1/2.12.1.json).

Check a version:

```bash
offing check pkg:nuget/CSharpFunctionalExtensions
```

NuGet marks 1 listed stable version(s) of CSharpFunctionalExtensions as deprecated (reasons: Legacy).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/CSharpFunctionalExtensions` |
| Affected versions | `vers:nuget/1.0.1` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-14 by ebb-gates@17, drafted by the `dotnet-2` importer |
| Review due | 2027-03-14 (90 days after the last review) |
| Rule ID | `dotnet.package.csharpfunctionalextensions.deprecated-1-0-1` |

## Sources

- [CSharpFunctionalExtensions NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/csharpfunctionalextensions/page/1.0.1/2.12.1.json) (accessed 2026-12-14)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [CSharpFunctionalExtensions is deprecated on NuGet](dotnet.package.csharpfunctionalextensions.deprecated-2-33-2.html)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.csharpfunctionalextensions.deprecated-1-0-1`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.csharpfunctionalextensions.deprecated-1-0-1.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.csharpfunctionalextensions.deprecated-1-0-1.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.csharpfunctionalextensions.deprecated-1-0-1.html",
      "headline": "CSharpFunctionalExtensions is deprecated on NuGet (1.0.1) — dates, impact, migration",
      "description": "NuGet marks 1 listed stable version(s) of CSharpFunctionalExtensions as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "CSharpFunctionalExtensions is deprecated on NuGet",
        "identifier": "pkg:nuget/CSharpFunctionalExtensions"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "CSharpFunctionalExtensions NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/csharpfunctionalextensions/page/1.0.1/2.12.1.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.csharpfunctionalextensions.deprecated-1-0-1.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.csharpfunctionalextensions.deprecated-1-0-1.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/CSharpFunctionalExtensions?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/1.0.1. Source: CSharpFunctionalExtensions NuGet registration page (https://api.nuget.org/v3/registration5-gz-semver2/csharpfunctionalextensions/page/1.0.1/2.12.1.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/CSharpFunctionalExtensions?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/CSharpFunctionalExtensions."
          }
        }
      ]
    }
  ]
}
</script>
