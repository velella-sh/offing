---
title: "AspNet.Security.OpenIdConnect.Primitives is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 5 listed stable version(s) of AspNet.Security.OpenIdConnect.Primitives as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.aspnet-security-openidconnect-primitives.0cfee86e50c8.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.aspnet-security-openidconnect-primitives.0cfee86e50c8.deprecated.html"
image: "/assets/og/dotnet.package.aspnet-security-openidconnect-primitives.0cfee86e50c8.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.aspnet-security-openidconnect-primitives.0cfee86e50c8.deprecated.json"
---

# AspNet.Security.OpenIdConnect.Primitives is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: OpenIddict.AspNetCore. Source: [AspNet.Security.OpenIdConnect.Primitives NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/aspnet.security.openidconnect.primitives/index.json).

Check a version:

```bash
offing check pkg:nuget/AspNet.Security.OpenIdConnect.Primitives
```

NuGet marks 5 listed stable version(s) of AspNet.Security.OpenIdConnect.Primitives as deprecated (reasons: Legacy). The publisher's message: "The aspnet-contrib OpenID Connect server middleware has been merged into OpenIddict 3.0. For more information, visit https://kevinchalet.com/2020/12/23/openiddict-3-0-general-availability/."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/AspNet.Security.OpenIdConnect.Primitives` |
| Affected versions | `vers:nuget/>=1.0.0\|<=2.0.0` |
| Date from the source | The source gives no day |
| Replacement | OpenIddict.AspNetCore |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.aspnet-security-openidconnect-primitives.0cfee86e50c8.deprecated` |

## Sources

- [AspNet.Security.OpenIdConnect.Primitives NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/aspnet.security.openidconnect.primitives/index.json) (accessed 2026-12-05)
- [OpenIddict.AspNetCore NuGet registration for the replacement release](https://api.nuget.org/v3/registration5-gz-semver2/openiddict.aspnetcore/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.aspnet-security-openidconnect-primitives.0cfee86e50c8.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.aspnet-security-openidconnect-primitives.0cfee86e50c8.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.aspnet-security-openidconnect-primitives.0cfee86e50c8.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.aspnet-security-openidconnect-primitives.0cfee86e50c8.deprecated.html",
      "headline": "AspNet.Security.OpenIdConnect.Primitives is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 5 listed stable version(s) of AspNet.Security.OpenIdConnect.Primitives as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "AspNet.Security.OpenIdConnect.Primitives is deprecated on NuGet",
        "identifier": "pkg:nuget/AspNet.Security.OpenIdConnect.Primitives"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "AspNet.Security.OpenIdConnect.Primitives NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/aspnet.security.openidconnect.primitives/index.json"
        },
        {
          "@type": "CreativeWork",
          "name": "OpenIddict.AspNetCore NuGet registration for the replacement release",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/openiddict.aspnetcore/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.aspnet-security-openidconnect-primitives.0cfee86e50c8.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.aspnet-security-openidconnect-primitives.0cfee86e50c8.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/AspNet.Security.OpenIdConnect.Primitives?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.0|\u003c=2.0.0. Source: AspNet.Security.OpenIdConnect.Primitives NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/aspnet.security.openidconnect.primitives/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/AspNet.Security.OpenIdConnect.Primitives?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "OpenIddict.AspNetCore"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/AspNet.Security.OpenIdConnect.Primitives?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/AspNet.Security.OpenIdConnect.Primitives."
          }
        }
      ]
    }
  ]
}
</script>
