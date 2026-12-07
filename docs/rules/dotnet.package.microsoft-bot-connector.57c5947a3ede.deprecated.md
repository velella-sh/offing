---
title: "Microsoft.Bot.Connector is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 1 listed stable version(s) of Microsoft.Bot.Connector as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.microsoft-bot-connector.57c5947a3ede.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.microsoft-bot-connector.57c5947a3ede.deprecated.html"
image: "/assets/og/dotnet.package.microsoft-bot-connector.57c5947a3ede.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.microsoft-bot-connector.57c5947a3ede.deprecated.json"
---

# Microsoft.Bot.Connector is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Microsoft.Agents.Connector. Source: [Microsoft.Bot.Connector NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.bot.connector/page/4.22.8/4.23.1.json).

Check a version:

```bash
offing check pkg:nuget/Microsoft.Bot.Connector
```

NuGet marks 1 listed stable version(s) of Microsoft.Bot.Connector as deprecated (reasons: Legacy). The publisher's message: "The Microsoft Bot Framework SDK has been deprecated and replaced by the Microsoft 365 Agents SDK. Migration guidance can be found here: https://learn.microsoft.com/en-us/microsoft-365/agents-sdk/bf-migration-guidance"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Microsoft.Bot.Connector` |
| Affected versions | `vers:nuget/4.23.1` |
| Date from the source | The source gives no day |
| Replacement | Microsoft.Agents.Connector |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.microsoft-bot-connector.57c5947a3ede.deprecated` |

## Sources

- [Microsoft.Bot.Connector NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.bot.connector/page/4.22.8/4.23.1.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.microsoft-bot-connector.57c5947a3ede.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-bot-connector.57c5947a3ede.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-bot-connector.57c5947a3ede.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.microsoft-bot-connector.57c5947a3ede.deprecated.html",
      "headline": "Microsoft.Bot.Connector is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 1 listed stable version(s) of Microsoft.Bot.Connector as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft.Bot.Connector is deprecated on NuGet",
        "identifier": "pkg:nuget/Microsoft.Bot.Connector"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft.Bot.Connector NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/microsoft.bot.connector/page/4.22.8/4.23.1.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-bot-connector.57c5947a3ede.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-bot-connector.57c5947a3ede.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Microsoft.Bot.Connector?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/4.23.1. Source: Microsoft.Bot.Connector NuGet registration page (https://api.nuget.org/v3/registration5-gz-semver2/microsoft.bot.connector/page/4.22.8/4.23.1.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Microsoft.Bot.Connector?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Microsoft.Agents.Connector"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Microsoft.Bot.Connector?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Microsoft.Bot.Connector."
          }
        }
      ]
    }
  ]
}
</script>
