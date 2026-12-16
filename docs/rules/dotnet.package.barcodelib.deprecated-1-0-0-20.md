---
title: "BarcodeLib is deprecated on NuGet (>=1.0.0.20|<=1.3.0) — dates, impact, migration"
description: "NuGet marks 6 listed stable version(s) of BarcodeLib as deprecated (reasons: CriticalBugs)."
layout: doc
permalink: "/rules/dotnet.package.barcodelib.deprecated-1-0-0-20.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.barcodelib.deprecated-1-0-0-20.html"
image: "/assets/og/dotnet.package.barcodelib.deprecated-1-0-0-20.svg"
review_date: "2026-12-13"
last_modified_at: "2026-12-13"
json_twin: "/rules/dotnet.package.barcodelib.deprecated-1-0-0-20.json"
---

# BarcodeLib is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: BarcodeLib. Source: [BarcodeLib NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/barcodelib/index.json).

Check a version:

```bash
offing check pkg:nuget/BarcodeLib
```

NuGet marks 6 listed stable version(s) of BarcodeLib as deprecated (reasons: CriticalBugs). The publisher's message: "Please update to the latest for critical bug fixes related to improper barcode generation"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/BarcodeLib` |
| Affected versions | `vers:nuget/>=1.0.0.20\|<=1.3.0` |
| Date from the source | The source gives no day |
| Replacement | BarcodeLib |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-13 by ebb-gates@15, drafted by the `dotnet-2` importer |
| Review due | 2027-03-13 (90 days after the last review) |
| Rule ID | `dotnet.package.barcodelib.deprecated-1-0-0-20` |

## Sources

- [BarcodeLib NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/barcodelib/index.json) (accessed 2026-12-13)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [BarcodeLib is deprecated on NuGet](dotnet.package.barcodelib.deprecated-2-2-10.html)
- [BarcodeLib is deprecated on NuGet](dotnet.package.barcodelib.deprecated-3-0-0.html)
- [BarcodeLib is deprecated on NuGet](dotnet.package.barcodelib.deprecated-3-1-1.html)
- [BarcodeLib is deprecated on NuGet](dotnet.package.barcodelib.deprecated-3-1-2.html)
- [BarcodeLib is deprecated on NuGet](dotnet.package.barcodelib.deprecated-3-1-3.html)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.barcodelib.deprecated-1-0-0-20`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.barcodelib.deprecated-1-0-0-20.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.barcodelib.deprecated-1-0-0-20.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.barcodelib.deprecated-1-0-0-20.html",
      "headline": "BarcodeLib is deprecated on NuGet (>=1.0.0.20|\u003c=1.3.0) — dates, impact, migration",
      "description": "NuGet marks 6 listed stable version(s) of BarcodeLib as deprecated (reasons: CriticalBugs).",
      "inLanguage": "en",
      "dateModified": "2026-12-13",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "BarcodeLib is deprecated on NuGet",
        "identifier": "pkg:nuget/BarcodeLib"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "BarcodeLib NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/barcodelib/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.barcodelib.deprecated-1-0-0-20.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.barcodelib.deprecated-1-0-0-20.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/BarcodeLib?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.0.20|\u003c=1.3.0. Source: BarcodeLib NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/barcodelib/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/BarcodeLib?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "BarcodeLib"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/BarcodeLib?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/BarcodeLib."
          }
        }
      ]
    }
  ]
}
</script>
