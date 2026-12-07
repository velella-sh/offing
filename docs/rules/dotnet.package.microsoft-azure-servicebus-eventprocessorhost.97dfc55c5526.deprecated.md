---
title: "Microsoft.Azure.ServiceBus.EventProcessorHost is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 44 listed stable version(s) of Microsoft.Azure.ServiceBus.EventProcessorHost as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.microsoft-azure-servicebus-eventprocessorhost.97dfc55c5526.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.microsoft-azure-servicebus-eventprocessorhost.97dfc55c5526.deprecated.html"
image: "/assets/og/dotnet.package.microsoft-azure-servicebus-eventprocessorhost.97dfc55c5526.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.microsoft-azure-servicebus-eventprocessorhost.97dfc55c5526.deprecated.json"
---

# Microsoft.Azure.ServiceBus.EventProcessorHost is deprecated on NuGet

**Deprecated** as of 2026-09-30. Replacement: Azure.Messaging.EventHubs.Processor. Source: [Microsoft.Azure.ServiceBus.EventProcessorHost NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.azure.servicebus.eventprocessorhost/index.json).

Check a version:

```bash
offing check pkg:nuget/Microsoft.Azure.ServiceBus.EventProcessorHost
```

NuGet marks 44 listed stable version(s) of Microsoft.Azure.ServiceBus.EventProcessorHost as deprecated (reasons: Legacy). The publisher's message: "Please note, this package is obsolete as of 9/30/2026 and is no longer maintained or monitored. Microsoft encourages you to upgrade to the replacement package, Azure.Messaging.EventHubs.Processor, to continue receiving updates. Refer to the migration guide (https://aka.ms/azsdk/net/migrate/eh) for guidance on upgrading. Refer to our deprecation policy (https://aka.ms/azsdk/support-policies) for more details."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Microsoft.Azure.ServiceBus.EventProcessorHost` |
| Affected versions | `vers:nuget/>=0.3.0\|<=5.0.1` |
| Date from the source | 2026-09-30 |
| Replacement | Azure.Messaging.EventHubs.Processor |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.microsoft-azure-servicebus-eventprocessorhost.97dfc55c5526.deprecated` |

## Sources

- [Microsoft.Azure.ServiceBus.EventProcessorHost NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/microsoft.azure.servicebus.eventprocessorhost/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.microsoft-azure-servicebus-eventprocessorhost.97dfc55c5526.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-azure-servicebus-eventprocessorhost.97dfc55c5526.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-azure-servicebus-eventprocessorhost.97dfc55c5526.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.microsoft-azure-servicebus-eventprocessorhost.97dfc55c5526.deprecated.html",
      "headline": "Microsoft.Azure.ServiceBus.EventProcessorHost is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 44 listed stable version(s) of Microsoft.Azure.ServiceBus.EventProcessorHost as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft.Azure.ServiceBus.EventProcessorHost is deprecated on NuGet",
        "identifier": "pkg:nuget/Microsoft.Azure.ServiceBus.EventProcessorHost"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft.Azure.ServiceBus.EventProcessorHost NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/microsoft.azure.servicebus.eventprocessorhost/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-azure-servicebus-eventprocessorhost.97dfc55c5526.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-azure-servicebus-eventprocessorhost.97dfc55c5526.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Microsoft.Azure.ServiceBus.EventProcessorHost?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2026-09-30. Affected versions: vers:nuget/>=0.3.0|\u003c=5.0.1. Source: Microsoft.Azure.ServiceBus.EventProcessorHost NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/microsoft.azure.servicebus.eventprocessorhost/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Microsoft.Azure.ServiceBus.EventProcessorHost?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Azure.Messaging.EventHubs.Processor"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Microsoft.Azure.ServiceBus.EventProcessorHost?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Microsoft.Azure.ServiceBus.EventProcessorHost."
          }
        }
      ]
    }
  ]
}
</script>
