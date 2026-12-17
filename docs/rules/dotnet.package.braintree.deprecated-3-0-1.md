---
title: "Braintree is deprecated on NuGet (>=3.0.1|<=3.14.0) — dates, impact, migration"
description: "NuGet marks 15 listed stable version(s) of Braintree as deprecated (reasons: CriticalBugs)."
layout: doc
permalink: "/rules/dotnet.package.braintree.deprecated-3-0-1.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.braintree.deprecated-3-0-1.html"
image: "/assets/og/dotnet.package.braintree.deprecated-3-0-1.svg"
review_date: "2026-12-13"
last_modified_at: "2026-12-13"
json_twin: "/rules/dotnet.package.braintree.deprecated-3-0-1.json"
---

# Braintree is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [Braintree NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/braintree/page/2.15.1/3.1.0.json).

Check a version:

```bash
offing check pkg:nuget/Braintree
```

NuGet marks 15 listed stable version(s) of Braintree as deprecated (reasons: CriticalBugs).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Braintree` |
| Affected versions | `vers:nuget/>=3.0.1\|<=3.14.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-13 by ebb-gates@15, drafted by the `dotnet-2` importer |
| Review due | 2027-03-13 (90 days after the last review) |
| Rule ID | `dotnet.package.braintree.deprecated-3-0-1` |

## Sources

- [Braintree NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/braintree/page/2.15.1/3.1.0.json) (accessed 2026-12-13)
- [Braintree NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/braintree/page/3.2.1/5.28.0.json) (accessed 2026-12-13)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Braintree is deprecated on NuGet](dotnet.package.braintree.deprecated-2-15-1.html)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.braintree.deprecated-3-0-1`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.braintree.deprecated-3-0-1.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.braintree.deprecated-3-0-1.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.braintree.deprecated-3-0-1.html",
      "headline": "Braintree is deprecated on NuGet (>=3.0.1|\u003c=3.14.0) — dates, impact, migration",
      "description": "NuGet marks 15 listed stable version(s) of Braintree as deprecated (reasons: CriticalBugs).",
      "inLanguage": "en",
      "dateModified": "2026-12-13",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Braintree is deprecated on NuGet",
        "identifier": "pkg:nuget/Braintree"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Braintree NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/braintree/page/2.15.1/3.1.0.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Braintree NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/braintree/page/3.2.1/5.28.0.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.braintree.deprecated-3-0-1.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.braintree.deprecated-3-0-1.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Braintree?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=3.0.1|\u003c=3.14.0. Source: Braintree NuGet registration page (https://api.nuget.org/v3/registration5-gz-semver2/braintree/page/2.15.1/3.1.0.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Braintree?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Braintree."
          }
        }
      ]
    }
  ]
}
</script>
