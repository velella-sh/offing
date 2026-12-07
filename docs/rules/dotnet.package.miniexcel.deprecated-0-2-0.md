---
title: "MiniExcel is deprecated on NuGet (>=0.2.0|<=1.31.3) — dates, impact, migration"
description: "NuGet marks 79 listed stable version(s) of MiniExcel as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.miniexcel.deprecated-0-2-0.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.miniexcel.deprecated-0-2-0.html"
image: "/assets/og/dotnet.package.miniexcel.deprecated-0-2-0.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.miniexcel.deprecated-0-2-0.json"
---

# MiniExcel is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [MiniExcel NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/miniexcel/page/0.0.0/0.19.3-beta.json).

Check a version:

```bash
offing check pkg:nuget/MiniExcel
```

NuGet marks 79 listed stable version(s) of MiniExcel as deprecated (reasons: Legacy).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/MiniExcel` |
| Affected versions | `vers:nuget/>=0.2.0\|<=1.31.3` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.miniexcel.deprecated-0-2-0` |

## Sources

- [MiniExcel NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/miniexcel/page/0.0.0/0.19.3-beta.json) (accessed 2026-12-05)
- [MiniExcel NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/miniexcel/page/0.20.0/1.44.1.json) (accessed 2026-12-05)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [MiniExcel is deprecated on NuGet](dotnet.package.miniexcel.deprecated-1-32-0.html)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.miniexcel.deprecated-0-2-0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.miniexcel.deprecated-0-2-0.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.miniexcel.deprecated-0-2-0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.miniexcel.deprecated-0-2-0.html",
      "headline": "MiniExcel is deprecated on NuGet (>=0.2.0|\u003c=1.31.3) — dates, impact, migration",
      "description": "NuGet marks 79 listed stable version(s) of MiniExcel as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "MiniExcel is deprecated on NuGet",
        "identifier": "pkg:nuget/MiniExcel"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "MiniExcel NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/miniexcel/page/0.0.0/0.19.3-beta.json"
        },
        {
          "@type": "CreativeWork",
          "name": "MiniExcel NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/miniexcel/page/0.20.0/1.44.1.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.miniexcel.deprecated-0-2-0.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.miniexcel.deprecated-0-2-0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/MiniExcel?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=0.2.0|\u003c=1.31.3. Source: MiniExcel NuGet registration page (https://api.nuget.org/v3/registration5-gz-semver2/miniexcel/page/0.0.0/0.19.3-beta.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/MiniExcel?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/MiniExcel."
          }
        }
      ]
    }
  ]
}
</script>
