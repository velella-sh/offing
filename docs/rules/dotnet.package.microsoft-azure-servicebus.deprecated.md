---
title: "Microsoft.Azure.ServiceBus is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks all 33 listed versions of Microsoft.Azure.ServiceBus as deprecated (reason: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.microsoft-azure-servicebus.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.microsoft-azure-servicebus.deprecated.html"
image: "/assets/og/dotnet.package.microsoft-azure-servicebus.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.microsoft-azure-servicebus.deprecated.json"
---

# Microsoft.Azure.ServiceBus is deprecated on NuGet

**Deprecated** as of 2026-09-30. Replacement: Azure.Messaging.ServiceBus. Source: [Microsoft.Azure.ServiceBus on NuGet (deprecation metadata)](https://www.nuget.org/packages/Microsoft.Azure.ServiceBus).

Check a version:

```bash
offing check pkg:nuget/Microsoft.Azure.ServiceBus
```

NuGet marks all 33 listed versions of Microsoft.Azure.ServiceBus as deprecated (reason: Legacy). The publisher's message: "Please note, this package is obsolete as of 9/30/2026 and is no longer maintained or monitored. Microsoft encourages you to upgrade to the replacement package, Azure.Messaging.ServiceBus, to continue receiving updates. Refer to the migration guide (https://aka.ms/azsdk/net/migrate/sb) for guidance on upgrading. Refer to our deprecation policy (https://aka.ms/azsdk/support-policies) for more details."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Microsoft.Azure.ServiceBus` |
| Affected versions | `vers:nuget/*` |
| Date from the source | 2026-09-30 |
| Replacement | Azure.Messaging.ServiceBus |
| Evidence last seen | 2026-10-19 |
| Reviewed | 2026-12-05 by arminazimi, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.microsoft-azure-servicebus.deprecated` |

## Sources

- [Microsoft.Azure.ServiceBus on NuGet (deprecation metadata)](https://www.nuget.org/packages/Microsoft.Azure.ServiceBus) (accessed 2026-10-19)
- [NuGet package deprecation](https://learn.microsoft.com/nuget/nuget-org/deprecate-packages) (accessed 2026-10-19)
- [Azure Service Bus SDK migration guide](https://github.com/Azure/azure-sdk-for-net/blob/main/sdk/servicebus/Azure.Messaging.ServiceBus/MigrationGuide.md) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep the namespace, queue, topic, and subscription names the same; only the client library changes.
- Read the migration guide first: message settlement, sessions, and retry options moved to ServiceBusClient, ServiceBusSender, ServiceBusReceiver, and ServiceBusProcessor.

**Steps**

1. **Move to Azure.Messaging.ServiceBus.** Replace Microsoft.Azure.ServiceBus with Azure.Messaging.ServiceBus and update QueueClient, TopicClient, and SubscriptionClient code to ServiceBusClient with senders, receivers, or processors.

**Verification**

- `dotnet build && dotnet test`: Build and test after the client library change.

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.microsoft-azure-servicebus.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-azure-servicebus.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-azure-servicebus.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.microsoft-azure-servicebus.deprecated.html",
      "headline": "Microsoft.Azure.ServiceBus is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks all 33 listed versions of Microsoft.Azure.ServiceBus as deprecated (reason: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft.Azure.ServiceBus is deprecated on NuGet",
        "identifier": "pkg:nuget/Microsoft.Azure.ServiceBus"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft.Azure.ServiceBus on NuGet (deprecation metadata)",
          "url": "https://www.nuget.org/packages/Microsoft.Azure.ServiceBus"
        },
        {
          "@type": "CreativeWork",
          "name": "NuGet package deprecation",
          "url": "https://learn.microsoft.com/nuget/nuget-org/deprecate-packages"
        },
        {
          "@type": "CreativeWork",
          "name": "Azure Service Bus SDK migration guide",
          "url": "https://github.com/Azure/azure-sdk-for-net/blob/main/sdk/servicebus/Azure.Messaging.ServiceBus/MigrationGuide.md"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.microsoft-azure-servicebus.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.microsoft-azure-servicebus.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Microsoft.Azure.ServiceBus?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2026-09-30. Affected versions: vers:nuget/*. Source: Microsoft.Azure.ServiceBus on NuGet (deprecation metadata) (https://www.nuget.org/packages/Microsoft.Azure.ServiceBus)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Microsoft.Azure.ServiceBus?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Azure.Messaging.ServiceBus"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Microsoft.Azure.ServiceBus?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Microsoft.Azure.ServiceBus."
          }
        }
      ]
    }
  ]
}
</script>
