---
title: "OpenTelemetry.Exporter.Jaeger is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 9 listed stable version(s) of OpenTelemetry.Exporter.Jaeger as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.opentelemetry-exporter-jaeger.6ed947ff12b1.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.opentelemetry-exporter-jaeger.6ed947ff12b1.deprecated.html"
image: "/assets/og/dotnet.package.opentelemetry-exporter-jaeger.6ed947ff12b1.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.opentelemetry-exporter-jaeger.6ed947ff12b1.deprecated.json"
---

# OpenTelemetry.Exporter.Jaeger is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: OpenTelemetry.Exporter.OpenTelemetryProtocol. Source: [OpenTelemetry.Exporter.Jaeger NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/opentelemetry.exporter.jaeger/index.json).

Check a version:

```bash
offing check pkg:nuget/OpenTelemetry.Exporter.Jaeger
```

NuGet marks 9 listed stable version(s) of OpenTelemetry.Exporter.Jaeger as deprecated (reasons: Legacy). The publisher's message: "Jaeger backends have added native support for ingesting traces in OTLP format. Please go through their doc for more details: https://www.jaegertracing.io/docs/1.48/apis/#opentelemetry-protocol-stable You could refer to this example on how to send traces to Jaeger using OTLP Exporter: https://github.com/open-telemetry/opentelemetry-dotnet/tree/e330e57b04fa3e51fe5d63b52bfff891fb5b7961/docs/trace/getting-started-jaeger"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/OpenTelemetry.Exporter.Jaeger` |
| Affected versions | `vers:nuget/>=1.0.1\|<=1.5.1` |
| Date from the source | The source gives no day |
| Replacement | OpenTelemetry.Exporter.OpenTelemetryProtocol |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.opentelemetry-exporter-jaeger.6ed947ff12b1.deprecated` |

## Sources

- [OpenTelemetry.Exporter.Jaeger NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/opentelemetry.exporter.jaeger/index.json) (accessed 2026-12-05)
- [OpenTelemetry.Exporter.OpenTelemetryProtocol NuGet registration for the replacement release](https://api.nuget.org/v3/registration5-gz-semver2/opentelemetry.exporter.opentelemetryprotocol/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.opentelemetry-exporter-jaeger.6ed947ff12b1.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.opentelemetry-exporter-jaeger.6ed947ff12b1.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.opentelemetry-exporter-jaeger.6ed947ff12b1.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.opentelemetry-exporter-jaeger.6ed947ff12b1.deprecated.html",
      "headline": "OpenTelemetry.Exporter.Jaeger is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 9 listed stable version(s) of OpenTelemetry.Exporter.Jaeger as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "OpenTelemetry.Exporter.Jaeger is deprecated on NuGet",
        "identifier": "pkg:nuget/OpenTelemetry.Exporter.Jaeger"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "OpenTelemetry.Exporter.Jaeger NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/opentelemetry.exporter.jaeger/index.json"
        },
        {
          "@type": "CreativeWork",
          "name": "OpenTelemetry.Exporter.OpenTelemetryProtocol NuGet registration for the replacement release",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/opentelemetry.exporter.opentelemetryprotocol/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.opentelemetry-exporter-jaeger.6ed947ff12b1.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.opentelemetry-exporter-jaeger.6ed947ff12b1.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/OpenTelemetry.Exporter.Jaeger?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.1|\u003c=1.5.1. Source: OpenTelemetry.Exporter.Jaeger NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/opentelemetry.exporter.jaeger/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/OpenTelemetry.Exporter.Jaeger?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "OpenTelemetry.Exporter.OpenTelemetryProtocol"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/OpenTelemetry.Exporter.Jaeger?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/OpenTelemetry.Exporter.Jaeger."
          }
        }
      ]
    }
  ]
}
</script>
