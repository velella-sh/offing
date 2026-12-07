---
title: "Quartz.Serialization.Json is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 1 listed stable version(s) of Quartz.Serialization.Json as deprecated (reasons: Legacy). The publisher's message: \"Renamed in 4.0. The 4.0.1 shim depends on the new id.\""
layout: doc
permalink: "/rules/dotnet.package.quartz-serialization-json.5262c985a8b4.deprecated-4-0-1.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.quartz-serialization-json.5262c985a8b4.deprecated-4-0-1.html"
image: "/assets/og/dotnet.package.quartz-serialization-json.5262c985a8b4.deprecated-4-0-1.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.quartz-serialization-json.5262c985a8b4.deprecated-4-0-1.json"
---

# Quartz.Serialization.Json is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Quartz.Serialization.Newtonsoft. Source: [Quartz.Serialization.Json NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/quartz.serialization.json/index.json).

Check a version:

```bash
offing check pkg:nuget/Quartz.Serialization.Json
```

NuGet marks 1 listed stable version(s) of Quartz.Serialization.Json as deprecated (reasons: Legacy). The publisher's message: "Renamed in 4.0. The 4.0.1 shim depends on the new id."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Quartz.Serialization.Json` |
| Affected versions | `vers:nuget/4.0.1` |
| Date from the source | The source gives no day |
| Replacement | Quartz.Serialization.Newtonsoft |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.quartz-serialization-json.5262c985a8b4.deprecated-4-0-1` |

## Sources

- [Quartz.Serialization.Json NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/quartz.serialization.json/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.quartz-serialization-json.5262c985a8b4.deprecated-4-0-1`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.quartz-serialization-json.5262c985a8b4.deprecated-4-0-1.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.quartz-serialization-json.5262c985a8b4.deprecated-4-0-1.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.quartz-serialization-json.5262c985a8b4.deprecated-4-0-1.html",
      "headline": "Quartz.Serialization.Json is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 1 listed stable version(s) of Quartz.Serialization.Json as deprecated (reasons: Legacy). The publisher's message: \"Renamed in 4.0. The 4.0.1 shim depends on the new id.\"",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Quartz.Serialization.Json is deprecated on NuGet",
        "identifier": "pkg:nuget/Quartz.Serialization.Json"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Quartz.Serialization.Json NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/quartz.serialization.json/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.quartz-serialization-json.5262c985a8b4.deprecated-4-0-1.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.quartz-serialization-json.5262c985a8b4.deprecated-4-0-1.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Quartz.Serialization.Json?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/4.0.1. Source: Quartz.Serialization.Json NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/quartz.serialization.json/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Quartz.Serialization.Json?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Quartz.Serialization.Newtonsoft"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Quartz.Serialization.Json?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Quartz.Serialization.Json."
          }
        }
      ]
    }
  ]
}
</script>
