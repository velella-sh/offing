---
title: "dotnet-sonarscanner is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 2 listed stable version(s) of dotnet-sonarscanner as deprecated (reasons: Other)."
layout: doc
permalink: "/rules/dotnet.package.dotnet-sonarscanner.9faeab9e4230.deprecated-9-2-0.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.dotnet-sonarscanner.9faeab9e4230.deprecated-9-2-0.html"
image: "/assets/og/dotnet.package.dotnet-sonarscanner.9faeab9e4230.deprecated-9-2-0.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/dotnet.package.dotnet-sonarscanner.9faeab9e4230.deprecated-9-2-0.json"
---

# dotnet-sonarscanner is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: dotnet-sonarscanner. Source: [dotnet-sonarscanner NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/dotnet-sonarscanner/index.json).

Check a version:

```bash
offing check pkg:nuget/dotnet-sonarscanner
```

NuGet marks 2 listed stable version(s) of dotnet-sonarscanner as deprecated (reasons: Other). The publisher's message: "A security vulnerability was discovered in this package, leading to its deprecation. Please upgrade to a newer version"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/dotnet-sonarscanner` |
| Affected versions | `vers:nuget/>=9.2.0\|<=9.2.1` |
| Date from the source | The source gives no day |
| Replacement | dotnet-sonarscanner |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-14 by ebb-gates@17, drafted by the `dotnet-2` importer |
| Review due | 2027-03-14 (90 days after the last review) |
| Rule ID | `dotnet.package.dotnet-sonarscanner.9faeab9e4230.deprecated-9-2-0` |

## Sources

- [dotnet-sonarscanner NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/dotnet-sonarscanner/index.json) (accessed 2026-12-14)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.dotnet-sonarscanner.9faeab9e4230.deprecated-9-2-0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.dotnet-sonarscanner.9faeab9e4230.deprecated-9-2-0.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.dotnet-sonarscanner.9faeab9e4230.deprecated-9-2-0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.dotnet-sonarscanner.9faeab9e4230.deprecated-9-2-0.html",
      "headline": "dotnet-sonarscanner is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 2 listed stable version(s) of dotnet-sonarscanner as deprecated (reasons: Other).",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "dotnet-sonarscanner is deprecated on NuGet",
        "identifier": "pkg:nuget/dotnet-sonarscanner"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "dotnet-sonarscanner NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/dotnet-sonarscanner/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.dotnet-sonarscanner.9faeab9e4230.deprecated-9-2-0.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.dotnet-sonarscanner.9faeab9e4230.deprecated-9-2-0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/dotnet-sonarscanner?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=9.2.0|\u003c=9.2.1. Source: dotnet-sonarscanner NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/dotnet-sonarscanner/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/dotnet-sonarscanner?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "dotnet-sonarscanner"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/dotnet-sonarscanner?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/dotnet-sonarscanner."
          }
        }
      ]
    }
  ]
}
</script>
