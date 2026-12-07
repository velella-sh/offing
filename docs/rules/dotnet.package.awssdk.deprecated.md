---
title: "AWSSDK is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 238 listed stable version(s) of AWSSDK as deprecated (reasons: Legacy). The publisher's message: \"AWS SDK for .NET version 1 and version 2 have reached the end of support."
layout: doc
permalink: "/rules/dotnet.package.awssdk.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.awssdk.deprecated.html"
image: "/assets/og/dotnet.package.awssdk.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.awssdk.deprecated.json"
---

# AWSSDK is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: AWSSDK.Core. Source: [AWSSDK NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/awssdk/page/1.3.4.1/1.5.12.1.json).

Check a version:

```bash
offing check pkg:nuget/AWSSDK
```

NuGet marks 238 listed stable version(s) of AWSSDK as deprecated (reasons: Legacy). The publisher's message: "AWS SDK for .NET version 1 and version 2 have reached the end of support. We will no longer publish any updates to .NET SDK V1 and .NET SDK V2, including critical bugs or security updates. We recommend that you migrate your applications to the latest major version AWS SDK for .NET version 3."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/AWSSDK` |
| Affected versions | `vers:nuget/>=1.3.4.1\|<=2.3.55.2` |
| Date from the source | The source gives no day |
| Replacement | AWSSDK.Core |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.awssdk.deprecated` |

## Sources

- [AWSSDK NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/awssdk/page/1.3.4.1/1.5.12.1.json) (accessed 2026-12-05)
- [AWSSDK NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/awssdk/page/1.5.13/2.0.0.2-beta.json) (accessed 2026-12-05)
- [AWSSDK NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/awssdk/page/2.0.0.3-beta/2.3.8.1.json) (accessed 2026-12-05)
- [AWSSDK NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/awssdk/page/2.3.9/2.3.55.2.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.awssdk.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.awssdk.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.awssdk.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.awssdk.deprecated.html",
      "headline": "AWSSDK is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 238 listed stable version(s) of AWSSDK as deprecated (reasons: Legacy). The publisher's message: \"AWS SDK for .NET version 1 and version 2 have reached the end of support.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "AWSSDK is deprecated on NuGet",
        "identifier": "pkg:nuget/AWSSDK"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "AWSSDK NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/awssdk/page/1.3.4.1/1.5.12.1.json"
        },
        {
          "@type": "CreativeWork",
          "name": "AWSSDK NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/awssdk/page/1.5.13/2.0.0.2-beta.json"
        },
        {
          "@type": "CreativeWork",
          "name": "AWSSDK NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/awssdk/page/2.0.0.3-beta/2.3.8.1.json"
        },
        {
          "@type": "CreativeWork",
          "name": "AWSSDK NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/awssdk/page/2.3.9/2.3.55.2.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.awssdk.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.awssdk.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/AWSSDK?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.3.4.1|\u003c=2.3.55.2. Source: AWSSDK NuGet registration page (https://api.nuget.org/v3/registration5-gz-semver2/awssdk/page/1.3.4.1/1.5.12.1.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/AWSSDK?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "AWSSDK.Core"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/AWSSDK?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/AWSSDK."
          }
        }
      ]
    }
  ]
}
</script>
