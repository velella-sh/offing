---
title: "Microsoft.IdentityModel.Clients.ActiveDirectory is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 61 listed stable version(s) of Microsoft.IdentityModel.Clients.ActiveDirectory as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.microsoft-identitymodel-clients-activedirectory.f88b6d9577d3.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.microsoft-identitymodel-clients-activedirectory.f88b6d9577d3.deprecated.html"
image: "/assets/og/dotnet.package.microsoft-identitymodel-clients-activedirectory.f88b6d9577d3.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.microsoft-identitymodel-clients-activedirectory.f88b6d9577d3.deprecated.json"
---

# Microsoft.IdentityModel.Clients.ActiveDirectory is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Microsoft.Identity.Client. Source: [Microsoft.IdentityModel.Clients.ActiveDirectory NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identitymodel.clients.activedirectory/index.json).

Check a version:

```bash
offing check pkg:nuget/Microsoft.IdentityModel.Clients.ActiveDirectory
```

NuGet marks 61 listed stable version(s) of Microsoft.IdentityModel.Clients.ActiveDirectory as deprecated (reasons: Legacy). The publisher's message: "Please note, a newer package is available Microsoft.Identity.Client. This package will continue to receive critical bug fixes until December 2022, we strongly encourage you to upgrade. See https://docs.microsoft.com/azure/active-directory/develop/msal-net-migration for Migration guide and more details."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Microsoft.IdentityModel.Clients.ActiveDirectory` |
| Affected versions | `vers:nuget/>=1.0.0\|<=5.3.0` |
| Date from the source | The source gives no day |
| Replacement | Microsoft.Identity.Client |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.microsoft-identitymodel-clients-activedirectory.f88b6d9577d3.deprecated` |

## Sources

- [Microsoft.IdentityModel.Clients.ActiveDirectory NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identitymodel.clients.activedirectory/index.json) (accessed 2026-12-05)
- [Microsoft.Identity.Client NuGet registration for the replacement release](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identity.client/page/4.77.1/4.93.0.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.microsoft-identitymodel-clients-activedirectory.f88b6d9577d3.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-identitymodel-clients-activedirectory.f88b6d9577d3.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-identitymodel-clients-activedirectory.f88b6d9577d3.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.microsoft-identitymodel-clients-activedirectory.f88b6d9577d3.deprecated.html",
      "headline": "Microsoft.IdentityModel.Clients.ActiveDirectory is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 61 listed stable version(s) of Microsoft.IdentityModel.Clients.ActiveDirectory as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft.IdentityModel.Clients.ActiveDirectory is deprecated on NuGet",
        "identifier": "pkg:nuget/Microsoft.IdentityModel.Clients.ActiveDirectory"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft.IdentityModel.Clients.ActiveDirectory NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identitymodel.clients.activedirectory/index.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Microsoft.Identity.Client NuGet registration for the replacement release",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identity.client/page/4.77.1/4.93.0.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-identitymodel-clients-activedirectory.f88b6d9577d3.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-identitymodel-clients-activedirectory.f88b6d9577d3.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Microsoft.IdentityModel.Clients.ActiveDirectory?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.0|\u003c=5.3.0. Source: Microsoft.IdentityModel.Clients.ActiveDirectory NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identitymodel.clients.activedirectory/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Microsoft.IdentityModel.Clients.ActiveDirectory?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Microsoft.Identity.Client"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Microsoft.IdentityModel.Clients.ActiveDirectory?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Microsoft.IdentityModel.Clients.ActiveDirectory."
          }
        }
      ]
    }
  ]
}
</script>
