---
title: "Constructs is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 5 listed stable version(s) of Constructs as deprecated (reasons: Other). The publisher's message: \"Accidentally released. Please use the 3.x version line\""
layout: doc
permalink: "/rules/dotnet.package.constructs.deprecated-4-0-0.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.constructs.deprecated-4-0-0.html"
image: "/assets/og/dotnet.package.constructs.deprecated-4-0-0.svg"
review_date: "2026-12-13"
last_modified_at: "2026-12-13"
json_twin: "/rules/dotnet.package.constructs.deprecated-4-0-0.json"
---

# Constructs is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Constructs. Source: [Constructs NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/constructs/page/3.4.320/10.0.28.json).

Check a version:

```bash
offing check pkg:nuget/Constructs
```

NuGet marks 5 listed stable version(s) of Constructs as deprecated (reasons: Other). The publisher's message: "Accidentally released. Please use the 3.x version line"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Constructs` |
| Affected versions | `vers:nuget/>=4.0.0\|<=7.0.1` |
| Date from the source | The source gives no day |
| Replacement | Constructs |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-13 by ebb-gates@15, drafted by the `dotnet-2` importer |
| Review due | 2027-03-13 (90 days after the last review) |
| Rule ID | `dotnet.package.constructs.deprecated-4-0-0` |

## Sources

- [Constructs NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/constructs/page/3.4.320/10.0.28.json) (accessed 2026-12-13)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.constructs.deprecated-4-0-0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.constructs.deprecated-4-0-0.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.constructs.deprecated-4-0-0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.constructs.deprecated-4-0-0.html",
      "headline": "Constructs is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 5 listed stable version(s) of Constructs as deprecated (reasons: Other). The publisher's message: \"Accidentally released. Please use the 3.x version line\"",
      "inLanguage": "en",
      "dateModified": "2026-12-13",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Constructs is deprecated on NuGet",
        "identifier": "pkg:nuget/Constructs"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Constructs NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/constructs/page/3.4.320/10.0.28.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.constructs.deprecated-4-0-0.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.constructs.deprecated-4-0-0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Constructs?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=4.0.0|\u003c=7.0.1. Source: Constructs NuGet registration page (https://api.nuget.org/v3/registration5-gz-semver2/constructs/page/3.4.320/10.0.28.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Constructs?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Constructs"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Constructs?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Constructs."
          }
        }
      ]
    }
  ]
}
</script>
