---
title: "WindowsAzure.Storage is deprecated on NuGet — dates, impact, migration"
description: "Microsoft marked every version of WindowsAzure.Storage as deprecated (reason: Legacy) because the package has been obsolete since 2023-03-31 and is no longer maintained or monitored."
layout: doc
permalink: "/rules/dotnet.package.windowsazure-storage.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.windowsazure-storage.deprecated.html"
image: "/assets/og/dotnet.package.windowsazure-storage.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.windowsazure-storage.deprecated.json"
---

# WindowsAzure.Storage is deprecated on NuGet

**Deprecated** as of 2023-03-31. Replacement: Azure.Storage.Blobs, Azure.Storage.Queues, Azure.Storage.Files.Shares, or Azure.Data.Tables, with Azure.Storage.Common. Source: [WindowsAzure.Storage on NuGet (deprecation metadata)](https://www.nuget.org/packages/WindowsAzure.Storage).

Check a version:

```bash
offing check pkg:nuget/WindowsAzure.Storage
```

Microsoft marked every version of WindowsAzure.Storage as deprecated (reason: Legacy) because the package has been obsolete since 2023-03-31 and is no longer maintained or monitored. The deprecation names Azure.Storage.Common as the replacement.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/WindowsAzure.Storage` |
| Affected versions | `vers:nuget/*` |
| Date from the source | 2023-03-31 |
| Replacement | Azure.Storage.Blobs, Azure.Storage.Queues, Azure.Storage.Files.Shares, or Azure.Data.Tables, with Azure.Storage.Common |
| Evidence last seen | 2026-10-17 |
| Reviewed | 2026-12-05 by arminazimi |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.windowsazure-storage.deprecated` |

## Sources

- [WindowsAzure.Storage on NuGet (deprecation metadata)](https://www.nuget.org/packages/WindowsAzure.Storage) (accessed 2026-12-05)
- [NuGet package deprecation](https://learn.microsoft.com/nuget/nuget-org/deprecate-packages) (accessed 2026-10-17)
- [Azure SDK support policies](https://azure.github.io/azure-sdk/policies_support.html) (accessed 2026-10-17)
- [Azure Table Storage SDK migration guide](https://github.com/Azure/azure-sdk-for-net/blob/main/sdk/tables/Azure.Data.Tables/MigrationGuide.md) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep the data format and the blob, queue, and table names the same; only the client library changes.

**Steps**

1. **Move to the Azure.Storage.* packages.** Replace WindowsAzure.Storage with the package for each service in use (Azure.Storage.Blobs, Azure.Storage.Queues, Azure.Storage.Files.Shares, or Azure.Data.Tables) and update CloudStorageAccount and CloudBlobClient code to the new client types.

**Verification**

- `dotnet build && dotnet test`: Build and test after the client library change.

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.windowsazure-storage.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.windowsazure-storage.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.windowsazure-storage.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.windowsazure-storage.deprecated.html",
      "headline": "WindowsAzure.Storage is deprecated on NuGet — dates, impact, migration",
      "description": "Microsoft marked every version of WindowsAzure.Storage as deprecated (reason: Legacy) because the package has been obsolete since 2023-03-31 and is no longer maintained or monitored.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "WindowsAzure.Storage is deprecated on NuGet",
        "identifier": "pkg:nuget/WindowsAzure.Storage"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "WindowsAzure.Storage on NuGet (deprecation metadata)",
          "url": "https://www.nuget.org/packages/WindowsAzure.Storage"
        },
        {
          "@type": "CreativeWork",
          "name": "NuGet package deprecation",
          "url": "https://learn.microsoft.com/nuget/nuget-org/deprecate-packages"
        },
        {
          "@type": "CreativeWork",
          "name": "Azure SDK support policies",
          "url": "https://azure.github.io/azure-sdk/policies_support.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Azure Table Storage SDK migration guide",
          "url": "https://github.com/Azure/azure-sdk-for-net/blob/main/sdk/tables/Azure.Data.Tables/MigrationGuide.md"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.windowsazure-storage.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.windowsazure-storage.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/WindowsAzure.Storage?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2023-03-31. Affected versions: vers:nuget/*. Source: WindowsAzure.Storage on NuGet (deprecation metadata) (https://www.nuget.org/packages/WindowsAzure.Storage)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/WindowsAzure.Storage?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Azure.Storage.Blobs, Azure.Storage.Queues, Azure.Storage.Files.Shares, or Azure.Data.Tables, with Azure.Storage.Common"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/WindowsAzure.Storage?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/WindowsAzure.Storage."
          }
        }
      ]
    }
  ]
}
</script>
