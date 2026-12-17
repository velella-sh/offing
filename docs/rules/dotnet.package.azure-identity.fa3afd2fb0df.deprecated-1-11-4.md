---
title: "Azure.Identity is deprecated on NuGet (>=1.11.4|<=1.17.0) — dates, impact, migration"
description: "NuGet marks 12 listed stable version(s) of Azure.Identity as deprecated (reasons: Other)."
layout: doc
permalink: "/rules/dotnet.package.azure-identity.fa3afd2fb0df.deprecated-1-11-4.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.azure-identity.fa3afd2fb0df.deprecated-1-11-4.html"
image: "/assets/og/dotnet.package.azure-identity.fa3afd2fb0df.deprecated-1-11-4.svg"
review_date: "2026-12-13"
last_modified_at: "2026-12-13"
json_twin: "/rules/dotnet.package.azure-identity.fa3afd2fb0df.deprecated-1-11-4.json"
---

# Azure.Identity is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [Azure.Identity NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/azure.identity/index.json).

Check a version:

```bash
offing check pkg:nuget/Azure.Identity
```

NuGet marks 12 listed stable version(s) of Azure.Identity as deprecated (reasons: Other). The publisher's message: "This version takes a dependency on a deprecated version of MSAL .NET (Microsoft.Identity.Client)."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Azure.Identity` |
| Affected versions | `vers:nuget/>=1.11.4\|<=1.17.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-13 by ebb-gates@15, drafted by the `dotnet-2` importer |
| Review due | 2027-03-13 (90 days after the last review) |
| Rule ID | `dotnet.package.azure-identity.fa3afd2fb0df.deprecated-1-11-4` |

## Sources

- [Azure.Identity NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/azure.identity/index.json) (accessed 2026-12-13)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Azure.Identity is deprecated on NuGet](dotnet.package.azure-identity.fa3afd2fb0df.deprecated-1-0-0.html)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.azure-identity.fa3afd2fb0df.deprecated-1-11-4`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.azure-identity.fa3afd2fb0df.deprecated-1-11-4.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.azure-identity.fa3afd2fb0df.deprecated-1-11-4.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.azure-identity.fa3afd2fb0df.deprecated-1-11-4.html",
      "headline": "Azure.Identity is deprecated on NuGet (>=1.11.4|\u003c=1.17.0) — dates, impact, migration",
      "description": "NuGet marks 12 listed stable version(s) of Azure.Identity as deprecated (reasons: Other).",
      "inLanguage": "en",
      "dateModified": "2026-12-13",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Azure.Identity is deprecated on NuGet",
        "identifier": "pkg:nuget/Azure.Identity"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Azure.Identity NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/azure.identity/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.azure-identity.fa3afd2fb0df.deprecated-1-11-4.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.azure-identity.fa3afd2fb0df.deprecated-1-11-4.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Azure.Identity?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.11.4|\u003c=1.17.0. Source: Azure.Identity NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/azure.identity/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Azure.Identity?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Azure.Identity."
          }
        }
      ]
    }
  ]
}
</script>
