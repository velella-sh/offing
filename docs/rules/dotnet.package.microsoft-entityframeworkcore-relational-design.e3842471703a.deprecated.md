---
title: "Microsoft.EntityFrameworkCore.Relational.Design is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 14 listed stable version(s) of Microsoft.EntityFrameworkCore.Relational.Design as deprecated (reasons: Legacy, Other)."
layout: doc
permalink: "/rules/dotnet.package.microsoft-entityframeworkcore-relational-design.e3842471703a.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.microsoft-entityframeworkcore-relational-design.e3842471703a.deprecated.html"
image: "/assets/og/dotnet.package.microsoft-entityframeworkcore-relational-design.e3842471703a.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.microsoft-entityframeworkcore-relational-design.e3842471703a.deprecated.json"
---

# Microsoft.EntityFrameworkCore.Relational.Design is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [Microsoft.EntityFrameworkCore.Relational.Design NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.entityframeworkcore.relational.design/index.json).

Check a version:

```bash
offing check pkg:nuget/Microsoft.EntityFrameworkCore.Relational.Design
```

NuGet marks 14 listed stable version(s) of Microsoft.EntityFrameworkCore.Relational.Design as deprecated (reasons: Legacy, Other). The publisher's message: "This package has been deprecated as part of the .NET Package Deprecation effort. You can learn more about it from https://github.com/dotnet/announcements/issues/217"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Microsoft.EntityFrameworkCore.Relational.Design` |
| Affected versions | `vers:nuget/>=1.0.0\|<=1.1.6` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.microsoft-entityframeworkcore-relational-design.e3842471703a.deprecated` |

## Sources

- [Microsoft.EntityFrameworkCore.Relational.Design NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.entityframeworkcore.relational.design/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.microsoft-entityframeworkcore-relational-design.e3842471703a.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-entityframeworkcore-relational-design.e3842471703a.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-entityframeworkcore-relational-design.e3842471703a.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.microsoft-entityframeworkcore-relational-design.e3842471703a.deprecated.html",
      "headline": "Microsoft.EntityFrameworkCore.Relational.Design is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 14 listed stable version(s) of Microsoft.EntityFrameworkCore.Relational.Design as deprecated (reasons: Legacy, Other).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft.EntityFrameworkCore.Relational.Design is deprecated on NuGet",
        "identifier": "pkg:nuget/Microsoft.EntityFrameworkCore.Relational.Design"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft.EntityFrameworkCore.Relational.Design NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/microsoft.entityframeworkcore.relational.design/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-entityframeworkcore-relational-design.e3842471703a.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-entityframeworkcore-relational-design.e3842471703a.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Microsoft.EntityFrameworkCore.Relational.Design?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.0|\u003c=1.1.6. Source: Microsoft.EntityFrameworkCore.Relational.Design NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/microsoft.entityframeworkcore.relational.design/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Microsoft.EntityFrameworkCore.Relational.Design?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Microsoft.EntityFrameworkCore.Relational.Design."
          }
        }
      ]
    }
  ]
}
</script>
