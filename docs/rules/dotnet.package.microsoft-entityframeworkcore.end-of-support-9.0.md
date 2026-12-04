---
title: "EF Core 9.0 reached end of support — dates, impact, migration"
description: "Microsoft lists 2026-11-10 as the last supported day for the stable EF Core 9.0 release line."
layout: doc
permalink: "/rules/dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0.html"
image: "/assets/og/dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0.svg"
review_date: "2026-12-02"
last_modified_at: "2026-12-02"
json_twin: "/rules/dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0.json"
---

# EF Core 9.0 reached end of support

**End of support** as of 2026-11-10. Source: [EF Core releases and planning](https://learn.microsoft.com/en-us/ef/core/what-is-new/).

Check a version:

```bash
offing check pkg:nuget/Microsoft.EntityFrameworkCore
```

Microsoft lists 2026-11-10 as the last supported day for the stable EF Core 9.0 release line.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Microsoft.EntityFrameworkCore` |
| Affected versions | `vers:nuget/>=9.0.0\|<9.1.0-0` |
| Date from the source | 2026-11-10 |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-02 by codex-agent |
| Review due | 2027-03-02 (90 days after the last review) |
| Rule ID | `dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0` |

## Sources

- [EF Core releases and planning](https://learn.microsoft.com/en-us/ef/core/what-is-new/) (accessed 2026-12-02)
- [Microsoft.EntityFrameworkCore 9.0.12 on the NuGet Gallery](https://www.nuget.org/packages/Microsoft.EntityFrameworkCore/9.0.12) (accessed 2026-12-02)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [EF Core 8.0 reached end of support](dotnet.package.microsoft-entityframeworkcore.end-of-support-8.0.html)

### Same ecosystem

- [BinaryFormatter serialization methods are obsolete](dotnet.api.binaryformatter.deprecated.html)
- [The in-box BinaryFormatter implementation is removed](dotnet.api.binaryformatter.removed.html)
- [Microsoft ASP.NET MVC 4 reached end of support](dotnet.package.microsoft-aspnet-mvc.end-of-support-4.html)
- [Microsoft.Azure.DocumentDB is deprecated on NuGet](dotnet.package.microsoft-azure-documentdb.deprecated.html)
- [Microsoft.Azure.ServiceBus is deprecated on NuGet](dotnet.package.microsoft-azure-servicebus.deprecated.html)
- [Microsoft.Azure.Storage.Blob is deprecated on NuGet](dotnet.package.microsoft-azure-storage-blob.deprecated.html)
- [WindowsAzure.Storage is deprecated on NuGet](dotnet.package.windowsazure-storage.deprecated.html)
- [.NET Core 1.0 is no longer supported](dotnet.runtime.end-of-support-1.0.html)


## Data

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0.html",
      "headline": "EF Core 9.0 reached end of support — dates, impact, migration",
      "description": "Microsoft lists 2026-11-10 as the last supported day for the stable EF Core 9.0 release line.",
      "inLanguage": "en",
      "dateModified": "2026-12-02",
      "keywords": [
        "end-of-support",
        "dotnet",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "EF Core 9.0 reached end of support",
        "identifier": "pkg:nuget/Microsoft.EntityFrameworkCore"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "EF Core releases and planning",
          "url": "https://learn.microsoft.com/en-us/ef/core/what-is-new/"
        },
        {
          "@type": "CreativeWork",
          "name": "Microsoft.EntityFrameworkCore 9.0.12 on the NuGet Gallery",
          "url": "https://www.nuget.org/packages/Microsoft.EntityFrameworkCore/9.0.12"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Microsoft.EntityFrameworkCore?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-11-10. Affected versions: vers:nuget/>=9.0.0|\u003c9.1.0-0. Source: EF Core releases and planning (https://learn.microsoft.com/en-us/ef/core/what-is-new/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Microsoft.EntityFrameworkCore?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Microsoft.EntityFrameworkCore."
          }
        }
      ]
    }
  ]
}
</script>
