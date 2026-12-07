---
title: "Nager.Date is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 30 listed stable version(s) of Nager.Date as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.nager-date.7c02ab95d2e8.deprecated-1-0-3.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.nager-date.7c02ab95d2e8.deprecated-1-0-3.html"
image: "/assets/og/dotnet.package.nager-date.7c02ab95d2e8.deprecated-1-0-3.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.nager-date.7c02ab95d2e8.deprecated-1-0-3.json"
---

# Nager.Date is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [Nager.Date NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/nager.date/page/1.0.0/1.22.4.json).

Check a version:

```bash
offing check pkg:nuget/Nager.Date
```

NuGet marks 30 listed stable version(s) of Nager.Date as deprecated (reasons: Legacy).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Nager.Date` |
| Affected versions | `vers:nuget/>=1.0.3\|<=1.29.2` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.nager-date.7c02ab95d2e8.deprecated-1-0-3` |

## Sources

- [Nager.Date NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/nager.date/page/1.0.0/1.22.4.json) (accessed 2026-12-05)
- [Nager.Date NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/nager.date/page/1.23.0/1.47.1.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.nager-date.7c02ab95d2e8.deprecated-1-0-3`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.nager-date.7c02ab95d2e8.deprecated-1-0-3.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.nager-date.7c02ab95d2e8.deprecated-1-0-3.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.nager-date.7c02ab95d2e8.deprecated-1-0-3.html",
      "headline": "Nager.Date is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 30 listed stable version(s) of Nager.Date as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Nager.Date is deprecated on NuGet",
        "identifier": "pkg:nuget/Nager.Date"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Nager.Date NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/nager.date/page/1.0.0/1.22.4.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Nager.Date NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/nager.date/page/1.23.0/1.47.1.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.nager-date.7c02ab95d2e8.deprecated-1-0-3.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.nager-date.7c02ab95d2e8.deprecated-1-0-3.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Nager.Date?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.3|\u003c=1.29.2. Source: Nager.Date NuGet registration page (https://api.nuget.org/v3/registration5-gz-semver2/nager.date/page/1.0.0/1.22.4.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Nager.Date?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Nager.Date."
          }
        }
      ]
    }
  ]
}
</script>
