---
title: "Serilog.Filters.Expressions is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 5 listed stable version(s) of Serilog.Filters.Expressions as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.serilog-filters-expressions.4e6a0eac8463.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.serilog-filters-expressions.4e6a0eac8463.deprecated.html"
image: "/assets/og/dotnet.package.serilog-filters-expressions.4e6a0eac8463.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.serilog-filters-expressions.4e6a0eac8463.deprecated.json"
---

# Serilog.Filters.Expressions is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Serilog.Expressions. Source: [Serilog.Filters.Expressions NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/serilog.filters.expressions/index.json).

Check a version:

```bash
offing check pkg:nuget/Serilog.Filters.Expressions
```

NuGet marks 5 listed stable version(s) of Serilog.Filters.Expressions as deprecated (reasons: Legacy). The publisher's message: "This package has been replaced by Serilog.Expressions, which provides an improved implementation of the functionality that was covered here."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Serilog.Filters.Expressions` |
| Affected versions | `vers:nuget/>=1.0.0\|<=2.1.0` |
| Date from the source | The source gives no day |
| Replacement | Serilog.Expressions |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.serilog-filters-expressions.4e6a0eac8463.deprecated` |

## Sources

- [Serilog.Filters.Expressions NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/serilog.filters.expressions/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.serilog-filters-expressions.4e6a0eac8463.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.serilog-filters-expressions.4e6a0eac8463.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.serilog-filters-expressions.4e6a0eac8463.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.serilog-filters-expressions.4e6a0eac8463.deprecated.html",
      "headline": "Serilog.Filters.Expressions is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 5 listed stable version(s) of Serilog.Filters.Expressions as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Serilog.Filters.Expressions is deprecated on NuGet",
        "identifier": "pkg:nuget/Serilog.Filters.Expressions"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Serilog.Filters.Expressions NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/serilog.filters.expressions/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.serilog-filters-expressions.4e6a0eac8463.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.serilog-filters-expressions.4e6a0eac8463.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Serilog.Filters.Expressions?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.0|\u003c=2.1.0. Source: Serilog.Filters.Expressions NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/serilog.filters.expressions/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Serilog.Filters.Expressions?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Serilog.Expressions"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Serilog.Filters.Expressions?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Serilog.Filters.Expressions."
          }
        }
      ]
    }
  ]
}
</script>
