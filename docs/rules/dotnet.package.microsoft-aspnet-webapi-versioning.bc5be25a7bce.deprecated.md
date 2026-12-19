---
title: "Microsoft.AspNet.WebApi.Versioning is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 16 listed stable version(s) of Microsoft.AspNet.WebApi.Versioning as deprecated (reasons: Other). The publisher's message: \"A newer package is available as of August 2022."
layout: doc
permalink: "/rules/dotnet.package.microsoft-aspnet-webapi-versioning.bc5be25a7bce.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.microsoft-aspnet-webapi-versioning.bc5be25a7bce.deprecated.html"
image: "/assets/og/dotnet.package.microsoft-aspnet-webapi-versioning.bc5be25a7bce.deprecated.svg"
review_date: "2026-12-16"
last_modified_at: "2026-12-16"
json_twin: "/rules/dotnet.package.microsoft-aspnet-webapi-versioning.bc5be25a7bce.deprecated.json"
---

# Microsoft.AspNet.WebApi.Versioning is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Asp.Versioning.WebApi. Source: [Microsoft.AspNet.WebApi.Versioning NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.aspnet.webapi.versioning/index.json).

Check a version:

```bash
offing check pkg:nuget/Microsoft.AspNet.WebApi.Versioning
```

NuGet marks 16 listed stable version(s) of Microsoft.AspNet.WebApi.Versioning as deprecated (reasons: Other). The publisher's message: "A newer package is available as of August 2022. While this package will continue to receive critical bug fixes, we strongly encourage you to upgrade. See the migration guide at https://github.com/dotnet/aspnet-api-versioning/wiki/Migration for more details."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Microsoft.AspNet.WebApi.Versioning` |
| Affected versions | `vers:nuget/>=2.0.0\|<=5.1.0` |
| Date from the source | The source gives no day |
| Replacement | Asp.Versioning.WebApi |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-16 by ebb-gates@18, drafted by the `dotnet-2` importer |
| Review due | 2027-03-16 (90 days after the last review) |
| Rule ID | `dotnet.package.microsoft-aspnet-webapi-versioning.bc5be25a7bce.deprecated` |

## Sources

- [Microsoft.AspNet.WebApi.Versioning NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.aspnet.webapi.versioning/index.json) (accessed 2026-12-16)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.microsoft-aspnet-webapi-versioning.bc5be25a7bce.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-aspnet-webapi-versioning.bc5be25a7bce.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-aspnet-webapi-versioning.bc5be25a7bce.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.microsoft-aspnet-webapi-versioning.bc5be25a7bce.deprecated.html",
      "headline": "Microsoft.AspNet.WebApi.Versioning is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 16 listed stable version(s) of Microsoft.AspNet.WebApi.Versioning as deprecated (reasons: Other). The publisher's message: \"A newer package is available as of August 2022.",
      "inLanguage": "en",
      "dateModified": "2026-12-16",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft.AspNet.WebApi.Versioning is deprecated on NuGet",
        "identifier": "pkg:nuget/Microsoft.AspNet.WebApi.Versioning"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft.AspNet.WebApi.Versioning NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/microsoft.aspnet.webapi.versioning/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-aspnet-webapi-versioning.bc5be25a7bce.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-aspnet-webapi-versioning.bc5be25a7bce.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Microsoft.AspNet.WebApi.Versioning?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=2.0.0|\u003c=5.1.0. Source: Microsoft.AspNet.WebApi.Versioning NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/microsoft.aspnet.webapi.versioning/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Microsoft.AspNet.WebApi.Versioning?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Asp.Versioning.WebApi"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Microsoft.AspNet.WebApi.Versioning?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Microsoft.AspNet.WebApi.Versioning."
          }
        }
      ]
    }
  ]
}
</script>
