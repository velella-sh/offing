---
title: "Microsoft.CodeAnalysis.VersionCheckAnalyzer is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 1 listed stable version(s) of Microsoft.CodeAnalysis.VersionCheckAnalyzer as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.microsoft-codeanalysis-versioncheckanalyzer.1ece38bdf7ac.deprecated-3-3-2.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.microsoft-codeanalysis-versioncheckanalyzer.1ece38bdf7ac.deprecated-3-3-2.html"
image: "/assets/og/dotnet.package.microsoft-codeanalysis-versioncheckanalyzer.1ece38bdf7ac.deprecated-3-3-2.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.microsoft-codeanalysis-versioncheckanalyzer.1ece38bdf7ac.deprecated-3-3-2.json"
---

# Microsoft.CodeAnalysis.VersionCheckAnalyzer is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Microsoft.CodeAnalysis.NetAnalyzers. Source: [Microsoft.CodeAnalysis.VersionCheckAnalyzer NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.codeanalysis.versioncheckanalyzer/index.json).

Check a version:

```bash
offing check pkg:nuget/Microsoft.CodeAnalysis.VersionCheckAnalyzer
```

NuGet marks 1 listed stable version(s) of Microsoft.CodeAnalysis.VersionCheckAnalyzer as deprecated (reasons: Legacy). The publisher's message: "Read our guide on how to "Migrate from FxCop analyzers to .NET analyzers" at https://docs.microsoft.com/visualstudio/code-quality/migrate-from-fxcop-analyzers-to-net-analyzers?view=vs-2019"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Microsoft.CodeAnalysis.VersionCheckAnalyzer` |
| Affected versions | `vers:nuget/3.3.2` |
| Date from the source | The source gives no day |
| Replacement | Microsoft.CodeAnalysis.NetAnalyzers |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.microsoft-codeanalysis-versioncheckanalyzer.1ece38bdf7ac.deprecated-3-3-2` |

## Sources

- [Microsoft.CodeAnalysis.VersionCheckAnalyzer NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.codeanalysis.versioncheckanalyzer/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.microsoft-codeanalysis-versioncheckanalyzer.1ece38bdf7ac.deprecated-3-3-2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-codeanalysis-versioncheckanalyzer.1ece38bdf7ac.deprecated-3-3-2.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-codeanalysis-versioncheckanalyzer.1ece38bdf7ac.deprecated-3-3-2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.microsoft-codeanalysis-versioncheckanalyzer.1ece38bdf7ac.deprecated-3-3-2.html",
      "headline": "Microsoft.CodeAnalysis.VersionCheckAnalyzer is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 1 listed stable version(s) of Microsoft.CodeAnalysis.VersionCheckAnalyzer as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft.CodeAnalysis.VersionCheckAnalyzer is deprecated on NuGet",
        "identifier": "pkg:nuget/Microsoft.CodeAnalysis.VersionCheckAnalyzer"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft.CodeAnalysis.VersionCheckAnalyzer NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/microsoft.codeanalysis.versioncheckanalyzer/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-codeanalysis-versioncheckanalyzer.1ece38bdf7ac.deprecated-3-3-2.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-codeanalysis-versioncheckanalyzer.1ece38bdf7ac.deprecated-3-3-2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Microsoft.CodeAnalysis.VersionCheckAnalyzer?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/3.3.2. Source: Microsoft.CodeAnalysis.VersionCheckAnalyzer NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/microsoft.codeanalysis.versioncheckanalyzer/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Microsoft.CodeAnalysis.VersionCheckAnalyzer?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Microsoft.CodeAnalysis.NetAnalyzers"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Microsoft.CodeAnalysis.VersionCheckAnalyzer?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Microsoft.CodeAnalysis.VersionCheckAnalyzer."
          }
        }
      ]
    }
  ]
}
</script>
