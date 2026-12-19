---
title: "FluentValidation.ValidatorAttribute is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 14 listed stable version(s) of FluentValidation.ValidatorAttribute as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.fluentvalidation-validatorattribute.31996d428ce3.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.fluentvalidation-validatorattribute.31996d428ce3.deprecated.html"
image: "/assets/og/dotnet.package.fluentvalidation-validatorattribute.31996d428ce3.deprecated.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/dotnet.package.fluentvalidation-validatorattribute.31996d428ce3.deprecated.json"
---

# FluentValidation.ValidatorAttribute is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [FluentValidation.ValidatorAttribute NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/fluentvalidation.validatorattribute/index.json).

Check a version:

```bash
offing check pkg:nuget/FluentValidation.ValidatorAttribute
```

NuGet marks 14 listed stable version(s) of FluentValidation.ValidatorAttribute as deprecated (reasons: Legacy).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/FluentValidation.ValidatorAttribute` |
| Affected versions | `vers:nuget/>=8.0.0\|<=8.6.1` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-14 by ebb-gates@17, drafted by the `dotnet-2` importer |
| Review due | 2027-03-14 (90 days after the last review) |
| Rule ID | `dotnet.package.fluentvalidation-validatorattribute.31996d428ce3.deprecated` |

## Sources

- [FluentValidation.ValidatorAttribute NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/fluentvalidation.validatorattribute/index.json) (accessed 2026-12-14)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.fluentvalidation-validatorattribute.31996d428ce3.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.fluentvalidation-validatorattribute.31996d428ce3.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.fluentvalidation-validatorattribute.31996d428ce3.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.fluentvalidation-validatorattribute.31996d428ce3.deprecated.html",
      "headline": "FluentValidation.ValidatorAttribute is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 14 listed stable version(s) of FluentValidation.ValidatorAttribute as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "FluentValidation.ValidatorAttribute is deprecated on NuGet",
        "identifier": "pkg:nuget/FluentValidation.ValidatorAttribute"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "FluentValidation.ValidatorAttribute NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fluentvalidation.validatorattribute/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.fluentvalidation-validatorattribute.31996d428ce3.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.fluentvalidation-validatorattribute.31996d428ce3.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/FluentValidation.ValidatorAttribute?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=8.0.0|\u003c=8.6.1. Source: FluentValidation.ValidatorAttribute NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/fluentvalidation.validatorattribute/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/FluentValidation.ValidatorAttribute?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/FluentValidation.ValidatorAttribute."
          }
        }
      ]
    }
  ]
}
</script>
