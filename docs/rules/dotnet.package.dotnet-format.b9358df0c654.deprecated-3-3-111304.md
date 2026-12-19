---
title: "dotnet-format is deprecated on NuGet (>=3.3.111304|<=5.1.250801) — dates, impact, migration"
description: "NuGet marks 6 listed stable version(s) of dotnet-format as deprecated (reasons: Legacy, Other). The publisher's message: \"This package has been deprecated as it is now included in the .NET SDK."
layout: doc
permalink: "/rules/dotnet.package.dotnet-format.b9358df0c654.deprecated-3-3-111304.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.dotnet-format.b9358df0c654.deprecated-3-3-111304.html"
image: "/assets/og/dotnet.package.dotnet-format.b9358df0c654.deprecated-3-3-111304.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/dotnet.package.dotnet-format.b9358df0c654.deprecated-3-3-111304.json"
---

# dotnet-format is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [dotnet-format NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/dotnet-format/index.json).

Check a version:

```bash
offing check pkg:nuget/dotnet-format
```

NuGet marks 6 listed stable version(s) of dotnet-format as deprecated (reasons: Legacy, Other). The publisher's message: "This package has been deprecated as it is now included in the .NET SDK. See https://github.com/dotnet/format/issues/1268 for more details."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/dotnet-format` |
| Affected versions | `vers:nuget/>=3.3.111304\|<=5.1.250801` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-14 by ebb-gates@17, drafted by the `dotnet-2` importer |
| Review due | 2027-03-14 (90 days after the last review) |
| Rule ID | `dotnet.package.dotnet-format.b9358df0c654.deprecated-3-3-111304` |

## Sources

- [dotnet-format NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/dotnet-format/index.json) (accessed 2026-12-14)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [dotnet-format is deprecated on NuGet](dotnet.package.dotnet-format.b9358df0c654.deprecated-3-0-2.html)
- [dotnet-format is deprecated on NuGet](dotnet.package.dotnet-format.b9358df0c654.deprecated-3-2-107702.html)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.dotnet-format.b9358df0c654.deprecated-3-3-111304`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.dotnet-format.b9358df0c654.deprecated-3-3-111304.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.dotnet-format.b9358df0c654.deprecated-3-3-111304.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.dotnet-format.b9358df0c654.deprecated-3-3-111304.html",
      "headline": "dotnet-format is deprecated on NuGet (>=3.3.111304|\u003c=5.1.250801) — dates, impact, migration",
      "description": "NuGet marks 6 listed stable version(s) of dotnet-format as deprecated (reasons: Legacy, Other). The publisher's message: \"This package has been deprecated as it is now included in the .NET SDK.",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "dotnet-format is deprecated on NuGet",
        "identifier": "pkg:nuget/dotnet-format"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "dotnet-format NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/dotnet-format/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.dotnet-format.b9358df0c654.deprecated-3-3-111304.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.dotnet-format.b9358df0c654.deprecated-3-3-111304.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/dotnet-format?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=3.3.111304|\u003c=5.1.250801. Source: dotnet-format NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/dotnet-format/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/dotnet-format?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/dotnet-format."
          }
        }
      ]
    }
  ]
}
</script>
