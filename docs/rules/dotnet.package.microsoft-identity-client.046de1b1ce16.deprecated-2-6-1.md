---
title: "Microsoft.Identity.Client is deprecated on NuGet (>=2.6.1|<=4.61.1) — dates, impact, migration"
description: "NuGet marks 101 listed stable version(s) of Microsoft.Identity.Client as deprecated (reasons: Legacy). The publisher's message: \"Move to latest Microsoft.Identity.Client."
layout: doc
permalink: "/rules/dotnet.package.microsoft-identity-client.046de1b1ce16.deprecated-2-6-1.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.microsoft-identity-client.046de1b1ce16.deprecated-2-6-1.html"
image: "/assets/og/dotnet.package.microsoft-identity-client.046de1b1ce16.deprecated-2-6-1.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.microsoft-identity-client.046de1b1ce16.deprecated-2-6-1.json"
---

# Microsoft.Identity.Client is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Microsoft.Identity.Client. Source: [Microsoft.Identity.Client NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identity.client/page/1.0.303251350-alpha/4.17.2.json).

Check a version:

```bash
offing check pkg:nuget/Microsoft.Identity.Client
```

NuGet marks 101 listed stable version(s) of Microsoft.Identity.Client as deprecated (reasons: Legacy). The publisher's message: "Move to latest Microsoft.Identity.Client. See https://aka.ms/msal/LTS for details."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Microsoft.Identity.Client` |
| Affected versions | `vers:nuget/>=2.6.1\|<=4.61.1` |
| Date from the source | The source gives no day |
| Replacement | Microsoft.Identity.Client |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.microsoft-identity-client.046de1b1ce16.deprecated-2-6-1` |

## Sources

- [Microsoft.Identity.Client NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identity.client/page/1.0.303251350-alpha/4.17.2.json) (accessed 2026-12-05)
- [Microsoft.Identity.Client NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identity.client/page/4.18.0/4.55.0-testpackage.json) (accessed 2026-12-05)
- [Microsoft.Identity.Client NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identity.client/page/4.55.0/4.77.0.json) (accessed 2026-12-05)
- [Microsoft.Identity.Client NuGet registration for the replacement release](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identity.client/page/4.77.1/4.93.0.json) (accessed 2026-12-05)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Microsoft.Identity.Client is deprecated on NuGet](dotnet.package.microsoft-identity-client.046de1b1ce16.deprecated-4-61-2.html)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.microsoft-identity-client.046de1b1ce16.deprecated-2-6-1`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-identity-client.046de1b1ce16.deprecated-2-6-1.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-identity-client.046de1b1ce16.deprecated-2-6-1.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.microsoft-identity-client.046de1b1ce16.deprecated-2-6-1.html",
      "headline": "Microsoft.Identity.Client is deprecated on NuGet (>=2.6.1|\u003c=4.61.1) — dates, impact, migration",
      "description": "NuGet marks 101 listed stable version(s) of Microsoft.Identity.Client as deprecated (reasons: Legacy). The publisher's message: \"Move to latest Microsoft.Identity.Client.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft.Identity.Client is deprecated on NuGet",
        "identifier": "pkg:nuget/Microsoft.Identity.Client"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft.Identity.Client NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identity.client/page/1.0.303251350-alpha/4.17.2.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Microsoft.Identity.Client NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identity.client/page/4.18.0/4.55.0-testpackage.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Microsoft.Identity.Client NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identity.client/page/4.55.0/4.77.0.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-identity-client.046de1b1ce16.deprecated-2-6-1.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-identity-client.046de1b1ce16.deprecated-2-6-1.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Microsoft.Identity.Client?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=2.6.1|\u003c=4.61.1. Source: Microsoft.Identity.Client NuGet registration page (https://api.nuget.org/v3/registration5-gz-semver2/microsoft.identity.client/page/1.0.303251350-alpha/4.17.2.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Microsoft.Identity.Client?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Microsoft.Identity.Client"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Microsoft.Identity.Client?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Microsoft.Identity.Client."
          }
        }
      ]
    }
  ]
}
</script>
