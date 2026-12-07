---
title: "ExpressionEvaluator is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 1 listed stable version(s) of ExpressionEvaluator as deprecated (reasons: Legacy). The publisher's message: \"Z.Expression.Eval is the most advanced Expression Evaluator."
layout: doc
permalink: "/rules/dotnet.package.expressionevaluator.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.expressionevaluator.deprecated.html"
image: "/assets/og/dotnet.package.expressionevaluator.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.expressionevaluator.deprecated.json"
---

# ExpressionEvaluator is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Z.Expressions.Eval. Source: [ExpressionEvaluator NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/expressionevaluator/index.json).

Check a version:

```bash
offing check pkg:nuget/ExpressionEvaluator
```

NuGet marks 1 listed stable version(s) of ExpressionEvaluator as deprecated (reasons: Legacy). The publisher's message: "Z.Expression.Eval is the most advanced Expression Evaluator. Evaluate, Compile and Execute C# code at runtime. Support: Dynamic LINQ, Extension Method, Expando Object, and more!"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/ExpressionEvaluator` |
| Affected versions | `vers:nuget/2.0.4` |
| Date from the source | The source gives no day |
| Replacement | Z.Expressions.Eval |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.expressionevaluator.deprecated` |

## Sources

- [ExpressionEvaluator NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/expressionevaluator/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.expressionevaluator.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.expressionevaluator.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.expressionevaluator.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.expressionevaluator.deprecated.html",
      "headline": "ExpressionEvaluator is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 1 listed stable version(s) of ExpressionEvaluator as deprecated (reasons: Legacy). The publisher's message: \"Z.Expression.Eval is the most advanced Expression Evaluator.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "ExpressionEvaluator is deprecated on NuGet",
        "identifier": "pkg:nuget/ExpressionEvaluator"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "ExpressionEvaluator NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/expressionevaluator/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.expressionevaluator.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.expressionevaluator.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/ExpressionEvaluator?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/2.0.4. Source: ExpressionEvaluator NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/expressionevaluator/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/ExpressionEvaluator?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Z.Expressions.Eval"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/ExpressionEvaluator?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/ExpressionEvaluator."
          }
        }
      ]
    }
  ]
}
</script>
