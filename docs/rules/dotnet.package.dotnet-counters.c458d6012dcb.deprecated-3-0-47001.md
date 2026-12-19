---
title: "dotnet-counters is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 20 listed stable version(s) of dotnet-counters as deprecated (reasons: Legacy). The publisher's message: \"This package has been deprecated as part of the .NET Package Deprecation effort."
layout: doc
permalink: "/rules/dotnet.package.dotnet-counters.c458d6012dcb.deprecated-3-0-47001.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.dotnet-counters.c458d6012dcb.deprecated-3-0-47001.html"
image: "/assets/og/dotnet.package.dotnet-counters.c458d6012dcb.deprecated-3-0-47001.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/dotnet.package.dotnet-counters.c458d6012dcb.deprecated-3-0-47001.json"
---

# dotnet-counters is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [dotnet-counters NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/dotnet-counters/index.json).

Check a version:

```bash
offing check pkg:nuget/dotnet-counters
```

NuGet marks 20 listed stable version(s) of dotnet-counters as deprecated (reasons: Legacy). The publisher's message: "This package has been deprecated as part of the .NET Package Deprecation effort. You can learn more about it from dotnet/core/issues/10347"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/dotnet-counters` |
| Affected versions | `vers:nuget/>=3.0.47001\|<=6.0.351802` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-14 by ebb-gates@17, drafted by the `dotnet-2` importer |
| Review due | 2027-03-14 (90 days after the last review) |
| Rule ID | `dotnet.package.dotnet-counters.c458d6012dcb.deprecated-3-0-47001` |

## Sources

- [dotnet-counters NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/dotnet-counters/index.json) (accessed 2026-12-14)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.dotnet-counters.c458d6012dcb.deprecated-3-0-47001`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.dotnet-counters.c458d6012dcb.deprecated-3-0-47001.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.dotnet-counters.c458d6012dcb.deprecated-3-0-47001.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.dotnet-counters.c458d6012dcb.deprecated-3-0-47001.html",
      "headline": "dotnet-counters is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 20 listed stable version(s) of dotnet-counters as deprecated (reasons: Legacy). The publisher's message: \"This package has been deprecated as part of the .NET Package Deprecation effort.",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "dotnet-counters is deprecated on NuGet",
        "identifier": "pkg:nuget/dotnet-counters"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "dotnet-counters NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/dotnet-counters/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.dotnet-counters.c458d6012dcb.deprecated-3-0-47001.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.dotnet-counters.c458d6012dcb.deprecated-3-0-47001.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/dotnet-counters?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=3.0.47001|\u003c=6.0.351802. Source: dotnet-counters NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/dotnet-counters/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/dotnet-counters?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/dotnet-counters."
          }
        }
      ]
    }
  ]
}
</script>
