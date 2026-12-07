---
title: "Microsoft.Rest.ClientRuntime.Azure.Authentication is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 17 listed stable version(s) of Microsoft.Rest.ClientRuntime.Azure.Authentication as deprecated (reasons: Other). The publisher's message: \"Thank you for the interest in this package."
layout: doc
permalink: "/rules/dotnet.package.microsoft-rest-clientruntime-azure-authentication.77d9fd228162.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.microsoft-rest-clientruntime-azure-authentication.77d9fd228162.deprecated.html"
image: "/assets/og/dotnet.package.microsoft-rest-clientruntime-azure-authentication.77d9fd228162.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.microsoft-rest-clientruntime-azure-authentication.77d9fd228162.deprecated.json"
---

# Microsoft.Rest.ClientRuntime.Azure.Authentication is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Azure.Identity. Source: [Microsoft.Rest.ClientRuntime.Azure.Authentication NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.rest.clientruntime.azure.authentication/index.json).

Check a version:

```bash
offing check pkg:nuget/Microsoft.Rest.ClientRuntime.Azure.Authentication
```

NuGet marks 17 listed stable version(s) of Microsoft.Rest.ClientRuntime.Azure.Authentication as deprecated (reasons: Other). The publisher's message: "Thank you for the interest in this package. If you are looking for the latest packages to interact with Azure Active Directory, please use the https://www.nuget.org/packages/Azure.Identity/, and you can find more information of this new package from https://learn.microsoft.com/en-us/dotnet/api/overview/azure/identity-readme?view=azure-dotnet. This package will continue to receive critical bug fixes until September 2023, we strongly encourage you to upgrade."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Microsoft.Rest.ClientRuntime.Azure.Authentication` |
| Affected versions | `vers:nuget/>=0.11.0\|<=2.4.1` |
| Date from the source | The source gives no day |
| Replacement | Azure.Identity |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.microsoft-rest-clientruntime-azure-authentication.77d9fd228162.deprecated` |

## Sources

- [Microsoft.Rest.ClientRuntime.Azure.Authentication NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.rest.clientruntime.azure.authentication/index.json) (accessed 2026-12-05)
- [Azure.Identity NuGet registration for the replacement release](https://api.nuget.org/v3/registration5-gz-semver2/azure.identity/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.microsoft-rest-clientruntime-azure-authentication.77d9fd228162.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-rest-clientruntime-azure-authentication.77d9fd228162.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-rest-clientruntime-azure-authentication.77d9fd228162.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.microsoft-rest-clientruntime-azure-authentication.77d9fd228162.deprecated.html",
      "headline": "Microsoft.Rest.ClientRuntime.Azure.Authentication is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 17 listed stable version(s) of Microsoft.Rest.ClientRuntime.Azure.Authentication as deprecated (reasons: Other). The publisher's message: \"Thank you for the interest in this package.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft.Rest.ClientRuntime.Azure.Authentication is deprecated on NuGet",
        "identifier": "pkg:nuget/Microsoft.Rest.ClientRuntime.Azure.Authentication"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft.Rest.ClientRuntime.Azure.Authentication NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/microsoft.rest.clientruntime.azure.authentication/index.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Azure.Identity NuGet registration for the replacement release",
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-rest-clientruntime-azure-authentication.77d9fd228162.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-rest-clientruntime-azure-authentication.77d9fd228162.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Microsoft.Rest.ClientRuntime.Azure.Authentication?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=0.11.0|\u003c=2.4.1. Source: Microsoft.Rest.ClientRuntime.Azure.Authentication NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/microsoft.rest.clientruntime.azure.authentication/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Microsoft.Rest.ClientRuntime.Azure.Authentication?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Azure.Identity"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Microsoft.Rest.ClientRuntime.Azure.Authentication?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Microsoft.Rest.ClientRuntime.Azure.Authentication."
          }
        }
      ]
    }
  ]
}
</script>
