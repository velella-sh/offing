---
title: "SumoLogic.Logging.Common is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 6 listed stable version(s) of SumoLogic.Logging.Common as deprecated (reasons: CriticalBugs, Legacy)."
layout: doc
permalink: "/rules/dotnet.package.sumologic-logging-common.e39fd4fad6de.deprecated-0-0-0-178.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.sumologic-logging-common.e39fd4fad6de.deprecated-0-0-0-178.html"
image: "/assets/og/dotnet.package.sumologic-logging-common.e39fd4fad6de.deprecated-0-0-0-178.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.sumologic-logging-common.e39fd4fad6de.deprecated-0-0-0-178.json"
---

# SumoLogic.Logging.Common is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [SumoLogic.Logging.Common NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/sumologic.logging.common/index.json).

Check a version:

```bash
offing check pkg:nuget/SumoLogic.Logging.Common
```

NuGet marks 6 listed stable version(s) of SumoLogic.Logging.Common as deprecated (reasons: CriticalBugs, Legacy).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/SumoLogic.Logging.Common` |
| Affected versions | `vers:nuget/>=0.0.0.178\|<=0.0.0.216` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.sumologic-logging-common.e39fd4fad6de.deprecated-0-0-0-178` |

## Sources

- [SumoLogic.Logging.Common NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/sumologic.logging.common/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.sumologic-logging-common.e39fd4fad6de.deprecated-0-0-0-178`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.sumologic-logging-common.e39fd4fad6de.deprecated-0-0-0-178.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.sumologic-logging-common.e39fd4fad6de.deprecated-0-0-0-178.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.sumologic-logging-common.e39fd4fad6de.deprecated-0-0-0-178.html",
      "headline": "SumoLogic.Logging.Common is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 6 listed stable version(s) of SumoLogic.Logging.Common as deprecated (reasons: CriticalBugs, Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "SumoLogic.Logging.Common is deprecated on NuGet",
        "identifier": "pkg:nuget/SumoLogic.Logging.Common"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "SumoLogic.Logging.Common NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/sumologic.logging.common/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.sumologic-logging-common.e39fd4fad6de.deprecated-0-0-0-178.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.sumologic-logging-common.e39fd4fad6de.deprecated-0-0-0-178.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/SumoLogic.Logging.Common?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=0.0.0.178|\u003c=0.0.0.216. Source: SumoLogic.Logging.Common NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/sumologic.logging.common/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/SumoLogic.Logging.Common?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/SumoLogic.Logging.Common."
          }
        }
      ]
    }
  ]
}
</script>
