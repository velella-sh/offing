---
title: "RadiantConnect is deprecated on NuGet (>=6.2.2|<=9.3.0) — dates, impact, migration"
description: "NuGet marks 10 listed stable version(s) of RadiantConnect as deprecated (reasons: CriticalBugs, Legacy)."
layout: doc
permalink: "/rules/dotnet.package.radiantconnect.deprecated-6-2-2.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.radiantconnect.deprecated-6-2-2.html"
image: "/assets/og/dotnet.package.radiantconnect.deprecated-6-2-2.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.radiantconnect.deprecated-6-2-2.json"
---

# RadiantConnect is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: RadiantConnect. Source: [RadiantConnect NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/radiantconnect/index.json).

Check a version:

```bash
offing check pkg:nuget/RadiantConnect
```

NuGet marks 10 listed stable version(s) of RadiantConnect as deprecated (reasons: CriticalBugs, Legacy). The publisher's message: "Please upgrade to latest version, 9.4.* and below have critical bugs and need major revision"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/RadiantConnect` |
| Affected versions | `vers:nuget/>=6.2.2\|<=9.3.0` |
| Date from the source | The source gives no day |
| Replacement | RadiantConnect |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.radiantconnect.deprecated-6-2-2` |

## Sources

- [RadiantConnect NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/radiantconnect/index.json) (accessed 2026-12-05)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [RadiantConnect is deprecated on NuGet](dotnet.package.radiantconnect.deprecated-2-0-0.html)
- [RadiantConnect is deprecated on NuGet](dotnet.package.radiantconnect.deprecated-5-0-0.html)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.radiantconnect.deprecated-6-2-2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.radiantconnect.deprecated-6-2-2.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.radiantconnect.deprecated-6-2-2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.radiantconnect.deprecated-6-2-2.html",
      "headline": "RadiantConnect is deprecated on NuGet (>=6.2.2|\u003c=9.3.0) — dates, impact, migration",
      "description": "NuGet marks 10 listed stable version(s) of RadiantConnect as deprecated (reasons: CriticalBugs, Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "RadiantConnect is deprecated on NuGet",
        "identifier": "pkg:nuget/RadiantConnect"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "RadiantConnect NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/radiantconnect/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.radiantconnect.deprecated-6-2-2.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.radiantconnect.deprecated-6-2-2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/RadiantConnect?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=6.2.2|\u003c=9.3.0. Source: RadiantConnect NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/radiantconnect/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/RadiantConnect?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "RadiantConnect"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/RadiantConnect?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/RadiantConnect."
          }
        }
      ]
    }
  ]
}
</script>
