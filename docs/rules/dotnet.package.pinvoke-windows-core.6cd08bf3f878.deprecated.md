---
title: "PInvoke.Windows.Core is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 25 listed stable version(s) of PInvoke.Windows.Core as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.pinvoke-windows-core.6cd08bf3f878.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.pinvoke-windows-core.6cd08bf3f878.deprecated.html"
image: "/assets/og/dotnet.package.pinvoke-windows-core.6cd08bf3f878.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.pinvoke-windows-core.6cd08bf3f878.deprecated.json"
---

# PInvoke.Windows.Core is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Microsoft.Windows.CsWin32. Source: [PInvoke.Windows.Core NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/pinvoke.windows.core/index.json).

Check a version:

```bash
offing check pkg:nuget/PInvoke.Windows.Core
```

NuGet marks 25 listed stable version(s) of PInvoke.Windows.Core as deprecated (reasons: Legacy). The publisher's message: "CsWin32 provides complete Win32 SDK and WDK APIs, generated exactly as needed by your library or application, without any added runtime dependencies. See https://github.com/dotnet/pinvoke/issues/565 for details."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/PInvoke.Windows.Core` |
| Affected versions | `vers:nuget/>=0.1.501\|<=0.7.124` |
| Date from the source | The source gives no day |
| Replacement | Microsoft.Windows.CsWin32 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.pinvoke-windows-core.6cd08bf3f878.deprecated` |

## Sources

- [PInvoke.Windows.Core NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/pinvoke.windows.core/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.pinvoke-windows-core.6cd08bf3f878.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.pinvoke-windows-core.6cd08bf3f878.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.pinvoke-windows-core.6cd08bf3f878.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.pinvoke-windows-core.6cd08bf3f878.deprecated.html",
      "headline": "PInvoke.Windows.Core is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 25 listed stable version(s) of PInvoke.Windows.Core as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "PInvoke.Windows.Core is deprecated on NuGet",
        "identifier": "pkg:nuget/PInvoke.Windows.Core"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "PInvoke.Windows.Core NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/pinvoke.windows.core/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.pinvoke-windows-core.6cd08bf3f878.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.pinvoke-windows-core.6cd08bf3f878.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/PInvoke.Windows.Core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=0.1.501|\u003c=0.7.124. Source: PInvoke.Windows.Core NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/pinvoke.windows.core/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/PInvoke.Windows.Core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Microsoft.Windows.CsWin32"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/PInvoke.Windows.Core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/PInvoke.Windows.Core."
          }
        }
      ]
    }
  ]
}
</script>
