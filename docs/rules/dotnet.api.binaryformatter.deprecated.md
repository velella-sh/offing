---
title: "BinaryFormatter serialization methods are obsolete — dates, impact, migration"
description: ".NET 5 marked BinaryFormatter.Serialize and BinaryFormatter.Deserialize obsolete under SYSLIB0011. Later releases tightened enforcement before .NET 9 removed the implementation."
layout: doc
permalink: "/rules/dotnet.api.binaryformatter.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.api.binaryformatter.deprecated.html"
image: "/assets/og/dotnet.api.binaryformatter.deprecated.svg"
review_date: "2026-12-02"
last_modified_at: "2026-12-02"
json_twin: "/rules/dotnet.api.binaryformatter.deprecated.json"
---

# BinaryFormatter serialization methods are obsolete

**Deprecated.** The source gives no day. Replacement: Migrate to an appropriate serializer, such as System.Text.Json.. Source: [BinaryFormatter serialization methods are obsolete and prohibited in ASP.NET apps](https://learn.microsoft.com/en-us/dotnet/core/compatibility/core-libraries/5.0/binaryformatter-serialization-obsolete).

Check a version:

```bash
offing check pkg:generic/dotnet
```

.NET 5 marked BinaryFormatter.Serialize and BinaryFormatter.Deserialize obsolete under SYSLIB0011. Later releases tightened enforcement before .NET 9 removed the implementation.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:generic/dotnet` |
| Affected versions | `vers:semver/>=5.0.0\|<9.0.0` |
| Date from the source | The source gives no day |
| Replacement | Migrate to an appropriate serializer, such as System.Text.Json. |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-02 by codex-agent |
| Review due | 2027-03-02 (90 days after the last review) |
| Rule ID | `dotnet.api.binaryformatter.deprecated` |

## Sources

- [BinaryFormatter serialization methods are obsolete and prohibited in ASP.NET apps](https://learn.microsoft.com/en-us/dotnet/core/compatibility/core-libraries/5.0/binaryformatter-serialization-obsolete) (accessed 2026-12-02)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [The in-box BinaryFormatter implementation is removed](dotnet.api.binaryformatter.removed.html)

### Same ecosystem

- [Microsoft ASP.NET MVC 4 reached end of support](dotnet.package.microsoft-aspnet-mvc.end-of-support-4.html)
- [Microsoft.Azure.DocumentDB is deprecated on NuGet](dotnet.package.microsoft-azure-documentdb.deprecated.html)
- [Microsoft.Azure.ServiceBus is deprecated on NuGet](dotnet.package.microsoft-azure-servicebus.deprecated.html)
- [Microsoft.Azure.Storage.Blob is deprecated on NuGet](dotnet.package.microsoft-azure-storage-blob.deprecated.html)
- [EF Core 8.0 reached end of support](dotnet.package.microsoft-entityframeworkcore.end-of-support-8.0.html)
- [EF Core 9.0 reached end of support](dotnet.package.microsoft-entityframeworkcore.end-of-support-9.0.html)
- [WindowsAzure.Storage is deprecated on NuGet](dotnet.package.windowsazure-storage.deprecated.html)
- [.NET Core 1.0 is no longer supported](dotnet.runtime.end-of-support-1.0.html)


## Data

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.api.binaryformatter.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.api.binaryformatter.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.api.binaryformatter.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.api.binaryformatter.deprecated.html",
      "headline": "BinaryFormatter serialization methods are obsolete — dates, impact, migration",
      "description": ".NET 5 marked BinaryFormatter.Serialize and BinaryFormatter.Deserialize obsolete under SYSLIB0011. Later releases tightened enforcement before .NET 9 removed the implementation.",
      "inLanguage": "en",
      "dateModified": "2026-12-02",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "BinaryFormatter serialization methods are obsolete",
        "identifier": "pkg:generic/dotnet"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "BinaryFormatter serialization methods are obsolete and prohibited in ASP.NET apps",
          "url": "https://learn.microsoft.com/en-us/dotnet/core/compatibility/core-libraries/5.0/binaryformatter-serialization-obsolete"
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
      "@id": "https://velella.sh/offing/rules/dotnet.api.binaryformatter.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.api.binaryformatter.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/dotnet?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:semver/>=5.0.0|\u003c9.0.0. Source: BinaryFormatter serialization methods are obsolete and prohibited in ASP.NET apps (https://learn.microsoft.com/en-us/dotnet/core/compatibility/core-libraries/5.0/binaryformatter-serialization-obsolete)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/dotnet?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Migrate to an appropriate serializer, such as System.Text.Json."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/dotnet?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/dotnet."
          }
        }
      ]
    }
  ]
}
</script>
