---
title: "Cake is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 120 listed stable version(s) of Cake as deprecated (reasons: Legacy). The publisher's message: \"We recommend using the Cake dotnet tool moving forward -…"
layout: doc
permalink: "/rules/dotnet.package.cake.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.cake.deprecated.html"
image: "/assets/og/dotnet.package.cake.deprecated.svg"
review_date: "2026-12-13"
last_modified_at: "2026-12-13"
json_twin: "/rules/dotnet.package.cake.deprecated.json"
---

# Cake is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Cake.Tool. Source: [Cake NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/cake/index.json).

Check a version:

```bash
offing check pkg:nuget/Cake
```

NuGet marks 120 listed stable version(s) of Cake as deprecated (reasons: Legacy). The publisher's message: "We recommend using the Cake dotnet tool moving forward - https://cakebuild.net/blog/2021/11/cake-v2.0.0-rc0001-released#supported-runners-and-required.net-version"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Cake` |
| Affected versions | `vers:nuget/>=0.0.2\|<=1.3.0` |
| Date from the source | The source gives no day |
| Replacement | Cake.Tool |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-13 by ebb-gates@15, drafted by the `dotnet-2` importer |
| Review due | 2027-03-13 (90 days after the last review) |
| Rule ID | `dotnet.package.cake.deprecated` |

## Sources

- [Cake NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/cake/index.json) (accessed 2026-12-13)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.cake.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.cake.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.cake.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.cake.deprecated.html",
      "headline": "Cake is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 120 listed stable version(s) of Cake as deprecated (reasons: Legacy). The publisher's message: \"We recommend using the Cake dotnet tool moving forward -…",
      "inLanguage": "en",
      "dateModified": "2026-12-13",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Cake is deprecated on NuGet",
        "identifier": "pkg:nuget/Cake"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Cake NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/cake/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.cake.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.cake.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Cake?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=0.0.2|\u003c=1.3.0. Source: Cake NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/cake/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Cake?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Cake.Tool"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Cake?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Cake."
          }
        }
      ]
    }
  ]
}
</script>
