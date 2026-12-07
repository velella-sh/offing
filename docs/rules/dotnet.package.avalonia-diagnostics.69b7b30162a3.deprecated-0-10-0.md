---
title: "Avalonia.Diagnostics is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 73 listed stable version(s) of Avalonia.Diagnostics as deprecated (reasons: Legacy). The publisher's message: \"Legacy DevTools are no longer maintained."
layout: doc
permalink: "/rules/dotnet.package.avalonia-diagnostics.69b7b30162a3.deprecated-0-10-0.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.avalonia-diagnostics.69b7b30162a3.deprecated-0-10-0.html"
image: "/assets/og/dotnet.package.avalonia-diagnostics.69b7b30162a3.deprecated-0-10-0.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.avalonia-diagnostics.69b7b30162a3.deprecated-0-10-0.json"
---

# Avalonia.Diagnostics is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: AvaloniaUI.DiagnosticsSupport. Source: [Avalonia.Diagnostics NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/avalonia.diagnostics/index.json).

Check a version:

```bash
offing check pkg:nuget/Avalonia.Diagnostics
```

NuGet marks 73 listed stable version(s) of Avalonia.Diagnostics as deprecated (reasons: Legacy). The publisher's message: "Legacy DevTools are no longer maintained. For Avalonia 11.2 or higher please switch to new AvaloniaUI.DiagnosticsSupport package."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Avalonia.Diagnostics` |
| Affected versions | `vers:nuget/>=0.10.0\|<=11.3.20` |
| Date from the source | The source gives no day |
| Replacement | AvaloniaUI.DiagnosticsSupport |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.avalonia-diagnostics.69b7b30162a3.deprecated-0-10-0` |

## Sources

- [Avalonia.Diagnostics NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/avalonia.diagnostics/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.avalonia-diagnostics.69b7b30162a3.deprecated-0-10-0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.avalonia-diagnostics.69b7b30162a3.deprecated-0-10-0.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.avalonia-diagnostics.69b7b30162a3.deprecated-0-10-0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.avalonia-diagnostics.69b7b30162a3.deprecated-0-10-0.html",
      "headline": "Avalonia.Diagnostics is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 73 listed stable version(s) of Avalonia.Diagnostics as deprecated (reasons: Legacy). The publisher's message: \"Legacy DevTools are no longer maintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Avalonia.Diagnostics is deprecated on NuGet",
        "identifier": "pkg:nuget/Avalonia.Diagnostics"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Avalonia.Diagnostics NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/avalonia.diagnostics/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.avalonia-diagnostics.69b7b30162a3.deprecated-0-10-0.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.avalonia-diagnostics.69b7b30162a3.deprecated-0-10-0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Avalonia.Diagnostics?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=0.10.0|\u003c=11.3.20. Source: Avalonia.Diagnostics NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/avalonia.diagnostics/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Avalonia.Diagnostics?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "AvaloniaUI.DiagnosticsSupport"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Avalonia.Diagnostics?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Avalonia.Diagnostics."
          }
        }
      ]
    }
  ]
}
</script>
