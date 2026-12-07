---
title: "The in-box BinaryFormatter implementation is removed — dates, impact, migration"
description: "Starting in .NET 9, the in-box BinaryFormatter implementation always throws PlatformNotSupportedException on use. The API remains callable but the implementation was removed."
layout: doc
permalink: "/rules/dotnet.api.binaryformatter.removed.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.api.binaryformatter.removed.html"
image: "/assets/og/dotnet.api.binaryformatter.removed.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/dotnet.api.binaryformatter.removed.json"
---

# The in-box BinaryFormatter implementation is removed

**Removed** as of 2024-11-12. Replacement: Migrate to an appropriate serializer, such as System.Text.Json.. Source: [In-box BinaryFormatter implementation removed and always throws](https://learn.microsoft.com/en-us/dotnet/core/compatibility/serialization/9.0/binaryformatter-removal).

Check a version:

```bash
offing check pkg:generic/dotnet
```

Starting in .NET 9, the in-box BinaryFormatter implementation always throws PlatformNotSupportedException on use. The API remains callable but the implementation was removed.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `dotnet` |
| Component | `pkg:generic/dotnet` |
| Affected versions | `vers:semver/>=9.0.0` |
| Date from the source | 2024-11-12 |
| Replacement | Migrate to an appropriate serializer, such as System.Text.Json. |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `dotnet.api.binaryformatter.removed` |

## Sources

- [In-box BinaryFormatter implementation removed and always throws](https://learn.microsoft.com/en-us/dotnet/core/compatibility/serialization/9.0/binaryformatter-removal) (accessed 2026-12-06)
- [.NET 9.0.0 release record](https://github.com/dotnet/core/blob/main/release-notes/9.0/9.0.0/9.0.0.md) (accessed 2026-12-05)
- [BinaryFormatter migration guide](https://learn.microsoft.com/en-us/dotnet/standard/serialization/binaryformatter-migration-guide/) (accessed 2026-12-06)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [BinaryFormatter serialization methods are obsolete](dotnet.api.binaryformatter.deprecated.html)

### Same ecosystem

- [Entity Framework 6.0 is unsupported](dotnet.ef6-6.0.html)
- [Entity Framework 6.1 is unsupported](dotnet.ef6-6.1.html)
- [Entity Framework 6.2 is unsupported](dotnet.ef6-6.2.html)
- [Entity Framework 6.3 is unsupported](dotnet.ef6-6.3.html)
- [Entity Framework 6.4 is unsupported](dotnet.ef6-6.4.html)
- [ABCpdf is deprecated on NuGet](dotnet.package.abcpdf.deprecated-12-5-0.html)
- [akavache.core is deprecated on NuGet](dotnet.package.akavache-core.eb0a140efd7f.deprecated-10-2-41.html)
- [Akka is deprecated on NuGet](dotnet.package.akka.deprecated-1-5-29.html)


## Data

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.api.binaryformatter.removed`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.api.binaryformatter.removed.html",
      "url": "https://velella.sh/offing/rules/dotnet.api.binaryformatter.removed.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.api.binaryformatter.removed.html",
      "headline": "The in-box BinaryFormatter implementation is removed — dates, impact, migration",
      "description": "Starting in .NET 9, the in-box BinaryFormatter implementation always throws PlatformNotSupportedException on use. The API remains callable but the implementation was removed.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "dotnet",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "The in-box BinaryFormatter implementation is removed",
        "identifier": "pkg:generic/dotnet"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "In-box BinaryFormatter implementation removed and always throws",
          "url": "https://learn.microsoft.com/en-us/dotnet/core/compatibility/serialization/9.0/binaryformatter-removal"
        },
        {
          "@type": "CreativeWork",
          "name": ".NET 9.0.0 release record",
          "url": "https://github.com/dotnet/core/blob/main/release-notes/9.0/9.0.0/9.0.0.md"
        },
        {
          "@type": "CreativeWork",
          "name": "BinaryFormatter migration guide",
          "url": "https://learn.microsoft.com/en-us/dotnet/standard/serialization/binaryformatter-migration-guide/"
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
      "@id": "https://velella.sh/offing/rules/dotnet.api.binaryformatter.removed.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.api.binaryformatter.removed.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/dotnet?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2024-11-12. Affected versions: vers:semver/>=9.0.0. Source: In-box BinaryFormatter implementation removed and always throws (https://learn.microsoft.com/en-us/dotnet/core/compatibility/serialization/9.0/binaryformatter-removal)."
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
