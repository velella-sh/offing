---
title: "Vogen is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 1 listed stable version of Vogen as deprecated (reason: Other). The publisher's message: \"This version might cause issues when upgrading from 8.0.5 due an assembly version stamp issue."
layout: doc
permalink: "/rules/dotnet.package.vogen.deprecated-8-0-6.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.vogen.deprecated-8-0-6.html"
image: "/assets/og/dotnet.package.vogen.deprecated-8-0-6.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/dotnet.package.vogen.deprecated-8-0-6.json"
---

# Vogen is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Vogen. Source: [Vogen NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/vogen/index.json).

Check a version:

```bash
offing check pkg:nuget/Vogen
```

NuGet marks 1 listed stable version of Vogen as deprecated (reason: Other). The publisher's message: "This version might cause issues when upgrading from 8.0.5 due an assembly version stamp issue. This is fixed in 8.0.7"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Vogen` |
| Affected versions | `vers:nuget/8.0.6` |
| Date from the source | The source gives no day |
| Replacement | Vogen |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `dotnet-2` importer |
| Review due | 2027-03-19 (90 days after the last review) |
| Rule ID | `dotnet.package.vogen.deprecated-8-0-6` |

## Sources

- [Vogen NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/vogen/index.json) (accessed 2026-12-19)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.vogen.deprecated-8-0-6`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.vogen.deprecated-8-0-6.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.vogen.deprecated-8-0-6.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.vogen.deprecated-8-0-6.html",
      "headline": "Vogen is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 1 listed stable version of Vogen as deprecated (reason: Other). The publisher's message: \"This version might cause issues when upgrading from 8.0.5 due an assembly version stamp issue.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Vogen is deprecated on NuGet",
        "identifier": "pkg:nuget/Vogen"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Vogen NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/vogen/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.vogen.deprecated-8-0-6.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.vogen.deprecated-8-0-6.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Vogen?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/8.0.6. Source: Vogen NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/vogen/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Vogen?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Vogen"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Vogen?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Vogen."
          }
        }
      ]
    }
  ]
}
</script>
