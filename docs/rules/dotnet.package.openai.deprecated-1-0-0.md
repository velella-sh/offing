---
title: "OpenAI is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 3 listed stable version(s) of OpenAI as deprecated (reasons: CriticalBugs, Legacy)."
layout: doc
permalink: "/rules/dotnet.package.openai.deprecated-1-0-0.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.openai.deprecated-1-0-0.html"
image: "/assets/og/dotnet.package.openai.deprecated-1-0-0.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.openai.deprecated-1-0-0.json"
---

# OpenAI is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: OpenAI. Source: [OpenAI NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/openai/index.json).

Check a version:

```bash
offing check pkg:nuget/OpenAI
```

NuGet marks 3 listed stable version(s) of OpenAI as deprecated (reasons: CriticalBugs, Legacy). The publisher's message: "OpenAI SDK package versions prior to v1.3 will not work with the current OpenAI API due to breaking changes with the OpenAI API. Please update to at least v1.3 of the SDK to restore functionality."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/OpenAI` |
| Affected versions | `vers:nuget/>=1.0.0\|<=1.2.0` |
| Date from the source | The source gives no day |
| Replacement | OpenAI |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.openai.deprecated-1-0-0` |

## Sources

- [OpenAI NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/openai/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.openai.deprecated-1-0-0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.openai.deprecated-1-0-0.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.openai.deprecated-1-0-0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.openai.deprecated-1-0-0.html",
      "headline": "OpenAI is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 3 listed stable version(s) of OpenAI as deprecated (reasons: CriticalBugs, Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "OpenAI is deprecated on NuGet",
        "identifier": "pkg:nuget/OpenAI"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "OpenAI NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/openai/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.openai.deprecated-1-0-0.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.openai.deprecated-1-0-0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/OpenAI?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.0|\u003c=1.2.0. Source: OpenAI NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/openai/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/OpenAI?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "OpenAI"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/OpenAI?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/OpenAI."
          }
        }
      ]
    }
  ]
}
</script>
