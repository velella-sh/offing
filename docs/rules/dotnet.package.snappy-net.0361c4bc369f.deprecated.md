---
title: "Snappy.NET is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 1 listed stable version(s) of Snappy.NET as deprecated (reasons: Legacy). The publisher's message: \"This library is no longer maintained, because I rarely use Windows or C++ these days."
layout: doc
permalink: "/rules/dotnet.package.snappy-net.0361c4bc369f.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.snappy-net.0361c4bc369f.deprecated.html"
image: "/assets/og/dotnet.package.snappy-net.0361c4bc369f.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.snappy-net.0361c4bc369f.deprecated.json"
---

# Snappy.NET is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: IronSnappy. Source: [Snappy.NET NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/snappy.net/index.json).

Check a version:

```bash
offing check pkg:nuget/Snappy.NET
```

NuGet marks 1 listed stable version(s) of Snappy.NET as deprecated (reasons: Legacy). The publisher's message: "This library is no longer maintained, because I rarely use Windows or C++ these days. It has not been updated in years. You are welcome to adopt the library if you find it useful."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Snappy.NET` |
| Affected versions | `vers:nuget/1.1.1.8` |
| Date from the source | The source gives no day |
| Replacement | IronSnappy |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.snappy-net.0361c4bc369f.deprecated` |

## Sources

- [Snappy.NET NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/snappy.net/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.snappy-net.0361c4bc369f.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.snappy-net.0361c4bc369f.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.snappy-net.0361c4bc369f.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.snappy-net.0361c4bc369f.deprecated.html",
      "headline": "Snappy.NET is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 1 listed stable version(s) of Snappy.NET as deprecated (reasons: Legacy). The publisher's message: \"This library is no longer maintained, because I rarely use Windows or C++ these days.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Snappy.NET is deprecated on NuGet",
        "identifier": "pkg:nuget/Snappy.NET"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Snappy.NET NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/snappy.net/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.snappy-net.0361c4bc369f.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.snappy-net.0361c4bc369f.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Snappy.NET?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/1.1.1.8. Source: Snappy.NET NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/snappy.net/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Snappy.NET?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "IronSnappy"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Snappy.NET?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Snappy.NET."
          }
        }
      ]
    }
  ]
}
</script>
