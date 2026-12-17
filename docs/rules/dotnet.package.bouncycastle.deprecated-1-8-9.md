---
title: "BouncyCastle is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 1 listed stable version(s) of BouncyCastle as deprecated (reasons: Legacy). The publisher's message: \"This package is no longer maintainted."
layout: doc
permalink: "/rules/dotnet.package.bouncycastle.deprecated-1-8-9.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.bouncycastle.deprecated-1-8-9.html"
image: "/assets/og/dotnet.package.bouncycastle.deprecated-1-8-9.svg"
review_date: "2026-12-13"
last_modified_at: "2026-12-13"
json_twin: "/rules/dotnet.package.bouncycastle.deprecated-1-8-9.json"
---

# BouncyCastle is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: BouncyCastle.Cryptography. Source: [BouncyCastle NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/bouncycastle/index.json).

Check a version:

```bash
offing check pkg:nuget/BouncyCastle
```

NuGet marks 1 listed stable version(s) of BouncyCastle as deprecated (reasons: Legacy). The publisher's message: "This package is no longer maintainted. Please, use official BouncyCastle.Cryptography package. See https://www.bouncycastle.org/csharp/"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/BouncyCastle` |
| Affected versions | `vers:nuget/1.8.9` |
| Date from the source | The source gives no day |
| Replacement | BouncyCastle.Cryptography |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-13 by ebb-gates@15, drafted by the `dotnet-2` importer |
| Review due | 2027-03-13 (90 days after the last review) |
| Rule ID | `dotnet.package.bouncycastle.deprecated-1-8-9` |

## Sources

- [BouncyCastle NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/bouncycastle/index.json) (accessed 2026-12-13)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.bouncycastle.deprecated-1-8-9`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.bouncycastle.deprecated-1-8-9.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.bouncycastle.deprecated-1-8-9.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.bouncycastle.deprecated-1-8-9.html",
      "headline": "BouncyCastle is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 1 listed stable version(s) of BouncyCastle as deprecated (reasons: Legacy). The publisher's message: \"This package is no longer maintainted.",
      "inLanguage": "en",
      "dateModified": "2026-12-13",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "BouncyCastle is deprecated on NuGet",
        "identifier": "pkg:nuget/BouncyCastle"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "BouncyCastle NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/bouncycastle/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.bouncycastle.deprecated-1-8-9.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.bouncycastle.deprecated-1-8-9.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/BouncyCastle?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/1.8.9. Source: BouncyCastle NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/bouncycastle/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/BouncyCastle?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "BouncyCastle.Cryptography"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/BouncyCastle?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/BouncyCastle."
          }
        }
      ]
    }
  ]
}
</script>
