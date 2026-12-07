---
title: "System.Linq.Dynamic is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 7 listed stable version(s) of System.Linq.Dynamic as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.system-linq-dynamic.b71044c66c36.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.system-linq-dynamic.b71044c66c36.deprecated.html"
image: "/assets/og/dotnet.package.system-linq-dynamic.b71044c66c36.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.system-linq-dynamic.b71044c66c36.deprecated.json"
---

# System.Linq.Dynamic is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: System.Linq.Dynamic.Core. Source: [System.Linq.Dynamic NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/system.linq.dynamic/index.json).

Check a version:

```bash
offing check pkg:nuget/System.Linq.Dynamic
```

NuGet marks 7 listed stable version(s) of System.Linq.Dynamic as deprecated (reasons: Legacy). The publisher's message: "Dynamic LINQ: https://www.nuget.org/packages/System.Linq.Dynamic.Core Dynamic LINQ (EF Core): https://www.nuget.org/packages/Microsoft.EntityFrameworkCore.DynamicLinq Dynamic LINQ (EF 6): https://www.nuget.org/packages/EntityFramework.DynamicLinq GitHub: https://github.com/zzzprojects/System.Linq.Dynamic.Core Website: https://dynamic-linq.net/"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/System.Linq.Dynamic` |
| Affected versions | `vers:nuget/>=1.0.0\|<=1.0.8` |
| Date from the source | The source gives no day |
| Replacement | System.Linq.Dynamic.Core |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.system-linq-dynamic.b71044c66c36.deprecated` |

## Sources

- [System.Linq.Dynamic NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/system.linq.dynamic/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.system-linq-dynamic.b71044c66c36.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.system-linq-dynamic.b71044c66c36.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.system-linq-dynamic.b71044c66c36.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.system-linq-dynamic.b71044c66c36.deprecated.html",
      "headline": "System.Linq.Dynamic is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 7 listed stable version(s) of System.Linq.Dynamic as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "System.Linq.Dynamic is deprecated on NuGet",
        "identifier": "pkg:nuget/System.Linq.Dynamic"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "System.Linq.Dynamic NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/system.linq.dynamic/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.system-linq-dynamic.b71044c66c36.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.system-linq-dynamic.b71044c66c36.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/System.Linq.Dynamic?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.0|\u003c=1.0.8. Source: System.Linq.Dynamic NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/system.linq.dynamic/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/System.Linq.Dynamic?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "System.Linq.Dynamic.Core"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/System.Linq.Dynamic?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/System.Linq.Dynamic."
          }
        }
      ]
    }
  ]
}
</script>
