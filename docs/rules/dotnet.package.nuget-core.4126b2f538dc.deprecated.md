---
title: "NuGet.Core is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 36 listed stable version(s) of NuGet.Core as deprecated (reasons: Legacy). The publisher's message: \"NuGet.Core is part of NuGet client v2 APIs."
layout: doc
permalink: "/rules/dotnet.package.nuget-core.4126b2f538dc.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.nuget-core.4126b2f538dc.deprecated.html"
image: "/assets/og/dotnet.package.nuget-core.4126b2f538dc.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.nuget-core.4126b2f538dc.deprecated.json"
---

# NuGet.Core is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: NuGet.Protocol. Source: [NuGet.Core NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/nuget.core/index.json).

Check a version:

```bash
offing check pkg:nuget/NuGet.Core
```

NuGet marks 36 listed stable version(s) of NuGet.Core as deprecated (reasons: Legacy). The publisher's message: "NuGet.Core is part of NuGet client v2 APIs. They have been replaced by NuGet client v3 and later APIs. https://docs.microsoft.com/en-us/nuget/reference/nuget-client-sdk"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/NuGet.Core` |
| Affected versions | `vers:nuget/>=1.0.1120.104\|<=2.14.0` |
| Date from the source | The source gives no day |
| Replacement | NuGet.Protocol |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.nuget-core.4126b2f538dc.deprecated` |

## Sources

- [NuGet.Core NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/nuget.core/index.json) (accessed 2026-12-05)
- [NuGet Client SDK and NuGet.Protocol guidance](https://learn.microsoft.com/en-us/nuget/reference/nuget-client-sdk) (accessed 2026-12-05)
- [NuGet.Protocol NuGet registration for the replacement release](https://api.nuget.org/v3/registration5-gz-semver2/nuget.protocol/page/6.11.2/8.0.0.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.nuget-core.4126b2f538dc.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.nuget-core.4126b2f538dc.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.nuget-core.4126b2f538dc.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.nuget-core.4126b2f538dc.deprecated.html",
      "headline": "NuGet.Core is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 36 listed stable version(s) of NuGet.Core as deprecated (reasons: Legacy). The publisher's message: \"NuGet.Core is part of NuGet client v2 APIs.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "NuGet.Core is deprecated on NuGet",
        "identifier": "pkg:nuget/NuGet.Core"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "NuGet.Core NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/nuget.core/index.json"
        },
        {
          "@type": "CreativeWork",
          "name": "NuGet Client SDK and NuGet.Protocol guidance",
          "url": "https://learn.microsoft.com/en-us/nuget/reference/nuget-client-sdk"
        },
        {
          "@type": "CreativeWork",
          "name": "NuGet.Protocol NuGet registration for the replacement release",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/nuget.protocol/page/6.11.2/8.0.0.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.nuget-core.4126b2f538dc.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.nuget-core.4126b2f538dc.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/NuGet.Core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.1120.104|\u003c=2.14.0. Source: NuGet.Core NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/nuget.core/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/NuGet.Core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "NuGet.Protocol"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/NuGet.Core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/NuGet.Core."
          }
        }
      ]
    }
  ]
}
</script>
