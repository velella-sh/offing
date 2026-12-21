---
title: "Microsoft.GameInput is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 3 listed stable versions of Microsoft.GameInput as deprecated (reason: CriticalBugs). The publisher's message: \"This version of GameInput has critical bugs. Please update to version 1+.\""
layout: doc
permalink: "/rules/dotnet.package.microsoft-gameinput.7938ac0e600d.deprecated-0-2303-22621-3036.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.microsoft-gameinput.7938ac0e600d.deprecated-0-2303-22621-3036.html"
image: "/assets/og/dotnet.package.microsoft-gameinput.7938ac0e600d.deprecated-0-2303-22621-3036.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/dotnet.package.microsoft-gameinput.7938ac0e600d.deprecated-0-2303-22621-3036.json"
---

# Microsoft.GameInput is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Microsoft.GameInput. Source: [Microsoft.GameInput NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.gameinput/index.json).

Check a version:

```bash
offing check pkg:nuget/Microsoft.GameInput
```

NuGet marks 3 listed stable versions of Microsoft.GameInput as deprecated (reason: CriticalBugs). The publisher's message: "This version of GameInput has critical bugs. Please update to version 1+."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Microsoft.GameInput` |
| Affected versions | `vers:nuget/>=0.2303.22621.3036\|<=0.2303.22621.3038` |
| Date from the source | The source gives no day |
| Replacement | Microsoft.GameInput |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `dotnet-2` importer |
| Review due | 2027-03-19 (90 days after the last review) |
| Rule ID | `dotnet.package.microsoft-gameinput.7938ac0e600d.deprecated-0-2303-22621-3036` |

## Sources

- [Microsoft.GameInput NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.gameinput/index.json) (accessed 2026-12-19)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.microsoft-gameinput.7938ac0e600d.deprecated-0-2303-22621-3036`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-gameinput.7938ac0e600d.deprecated-0-2303-22621-3036.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-gameinput.7938ac0e600d.deprecated-0-2303-22621-3036.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.microsoft-gameinput.7938ac0e600d.deprecated-0-2303-22621-3036.html",
      "headline": "Microsoft.GameInput is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 3 listed stable versions of Microsoft.GameInput as deprecated (reason: CriticalBugs). The publisher's message: \"This version of GameInput has critical bugs. Please update to version 1+.\"",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft.GameInput is deprecated on NuGet",
        "identifier": "pkg:nuget/Microsoft.GameInput"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft.GameInput NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/microsoft.gameinput/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-gameinput.7938ac0e600d.deprecated-0-2303-22621-3036.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-gameinput.7938ac0e600d.deprecated-0-2303-22621-3036.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Microsoft.GameInput?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=0.2303.22621.3036|\u003c=0.2303.22621.3038. Source: Microsoft.GameInput NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/microsoft.gameinput/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Microsoft.GameInput?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Microsoft.GameInput"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Microsoft.GameInput?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Microsoft.GameInput."
          }
        }
      ]
    }
  ]
}
</script>
