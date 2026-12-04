---
title: "Microsoft ASP.NET MVC 4 reached end of support — dates, impact, migration"
description: "The official ASP.NET support policy lists 2019-07-01 as the end of support for ASP.NET MVC 4. The NuGet Gallery publishes the MVC 4 runtime assemblies under Microsoft.AspNet.Mvc."
layout: doc
permalink: "/rules/dotnet.package.microsoft-aspnet-mvc.end-of-support-4.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.microsoft-aspnet-mvc.end-of-support-4.html"
image: "/assets/og/dotnet.package.microsoft-aspnet-mvc.end-of-support-4.svg"
review_date: "2026-12-02"
last_modified_at: "2026-12-02"
json_twin: "/rules/dotnet.package.microsoft-aspnet-mvc.end-of-support-4.json"
---

# Microsoft ASP.NET MVC 4 reached end of support

**End of support** as of 2019-07-01. Source: [ASP.NET official support policy](https://dotnet.microsoft.com/en-us/platform/support/policy/aspnet).

Check a version:

```bash
offing check pkg:nuget/Microsoft.AspNet.Mvc
```

The official ASP.NET support policy lists 2019-07-01 as the end of support for ASP.NET MVC 4. The NuGet Gallery publishes the MVC 4 runtime assemblies under Microsoft.AspNet.Mvc.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Microsoft.AspNet.Mvc` |
| Affected versions | `vers:nuget/>=4.0.0\|<5.0.0-0` |
| Date from the source | 2019-07-01 |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-02 by codex-agent |
| Review due | 2027-03-02 (90 days after the last review) |
| Rule ID | `dotnet.package.microsoft-aspnet-mvc.end-of-support-4` |

## Sources

- [ASP.NET official support policy](https://dotnet.microsoft.com/en-us/platform/support/policy/aspnet) (accessed 2026-12-02)
- [Microsoft.AspNet.Mvc 4.0.20710 on the NuGet Gallery](https://www.nuget.org/packages/Microsoft.AspNet.Mvc/4.0.20710) (accessed 2026-12-02)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [BinaryFormatter serialization methods are obsolete](dotnet.api.binaryformatter.deprecated.html)
- [The in-box BinaryFormatter implementation is removed](dotnet.api.binaryformatter.removed.html)
- [Microsoft.Azure.DocumentDB is deprecated on NuGet](dotnet.package.microsoft-azure-documentdb.deprecated.html)
- [Microsoft.Azure.ServiceBus is deprecated on NuGet](dotnet.package.microsoft-azure-servicebus.deprecated.html)
- [Microsoft.Azure.Storage.Blob is deprecated on NuGet](dotnet.package.microsoft-azure-storage-blob.deprecated.html)
- [EF Core 8.0 reached end of support](dotnet.package.microsoft-entityframeworkcore.end-of-support-8.0.html)
- [EF Core 9.0 reached end of support](dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0.html)
- [WindowsAzure.Storage is deprecated on NuGet](dotnet.package.windowsazure-storage.deprecated.html)


## Data

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.microsoft-aspnet-mvc.end-of-support-4`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-aspnet-mvc.end-of-support-4.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-aspnet-mvc.end-of-support-4.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.microsoft-aspnet-mvc.end-of-support-4.html",
      "headline": "Microsoft ASP.NET MVC 4 reached end of support — dates, impact, migration",
      "description": "The official ASP.NET support policy lists 2019-07-01 as the end of support for ASP.NET MVC 4. The NuGet Gallery publishes the MVC 4 runtime assemblies under Microsoft.AspNet.Mvc.",
      "inLanguage": "en",
      "dateModified": "2026-12-02",
      "keywords": [
        "end-of-support",
        "dotnet",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft ASP.NET MVC 4 reached end of support",
        "identifier": "pkg:nuget/Microsoft.AspNet.Mvc"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "ASP.NET official support policy",
          "url": "https://dotnet.microsoft.com/en-us/platform/support/policy/aspnet"
        },
        {
          "@type": "CreativeWork",
          "name": "Microsoft.AspNet.Mvc 4.0.20710 on the NuGet Gallery",
          "url": "https://www.nuget.org/packages/Microsoft.AspNet.Mvc/4.0.20710"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-aspnet-mvc.end-of-support-4.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-aspnet-mvc.end-of-support-4.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Microsoft.AspNet.Mvc?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2019-07-01. Affected versions: vers:nuget/>=4.0.0|\u003c5.0.0-0. Source: ASP.NET official support policy (https://dotnet.microsoft.com/en-us/platform/support/policy/aspnet)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Microsoft.AspNet.Mvc?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Microsoft.AspNet.Mvc."
          }
        }
      ]
    }
  ]
}
</script>
