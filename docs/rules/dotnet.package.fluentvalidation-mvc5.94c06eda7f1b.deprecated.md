---
title: "FluentValidation.MVC5 is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 42 listed stable version(s) of FluentValidation.MVC5 as deprecated (reasons: Legacy). The publisher's message: \"FluentValidation no longer supports ASP.NET MVC 5\""
layout: doc
permalink: "/rules/dotnet.package.fluentvalidation-mvc5.94c06eda7f1b.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.fluentvalidation-mvc5.94c06eda7f1b.deprecated.html"
image: "/assets/og/dotnet.package.fluentvalidation-mvc5.94c06eda7f1b.deprecated.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/dotnet.package.fluentvalidation-mvc5.94c06eda7f1b.deprecated.json"
---

# FluentValidation.MVC5 is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [FluentValidation.MVC5 NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/fluentvalidation.mvc5/index.json).

Check a version:

```bash
offing check pkg:nuget/FluentValidation.MVC5
```

NuGet marks 42 listed stable version(s) of FluentValidation.MVC5 as deprecated (reasons: Legacy). The publisher's message: "FluentValidation no longer supports ASP.NET MVC 5"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/FluentValidation.MVC5` |
| Affected versions | `vers:nuget/>=5.0.0.1\|<=8.6.1` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-14 by ebb-gates@17, drafted by the `dotnet-2` importer |
| Review due | 2027-03-14 (90 days after the last review) |
| Rule ID | `dotnet.package.fluentvalidation-mvc5.94c06eda7f1b.deprecated` |

## Sources

- [FluentValidation.MVC5 NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/fluentvalidation.mvc5/index.json) (accessed 2026-12-14)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.fluentvalidation-mvc5.94c06eda7f1b.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.fluentvalidation-mvc5.94c06eda7f1b.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.fluentvalidation-mvc5.94c06eda7f1b.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.fluentvalidation-mvc5.94c06eda7f1b.deprecated.html",
      "headline": "FluentValidation.MVC5 is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 42 listed stable version(s) of FluentValidation.MVC5 as deprecated (reasons: Legacy). The publisher's message: \"FluentValidation no longer supports ASP.NET MVC 5\"",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "FluentValidation.MVC5 is deprecated on NuGet",
        "identifier": "pkg:nuget/FluentValidation.MVC5"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "FluentValidation.MVC5 NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fluentvalidation.mvc5/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.fluentvalidation-mvc5.94c06eda7f1b.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.fluentvalidation-mvc5.94c06eda7f1b.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/FluentValidation.MVC5?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=5.0.0.1|\u003c=8.6.1. Source: FluentValidation.MVC5 NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/fluentvalidation.mvc5/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/FluentValidation.MVC5?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/FluentValidation.MVC5."
          }
        }
      ]
    }
  ]
}
</script>
