---
title: "Serilog.Sinks.RollingFile is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 8 listed stable version(s) of Serilog.Sinks.RollingFile as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.serilog-sinks-rollingfile.2bcbcbc3184f.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.serilog-sinks-rollingfile.2bcbcbc3184f.deprecated.html"
image: "/assets/og/dotnet.package.serilog-sinks-rollingfile.2bcbcbc3184f.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.serilog-sinks-rollingfile.2bcbcbc3184f.deprecated.json"
---

# Serilog.Sinks.RollingFile is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Serilog.Sinks.File. Source: [Serilog.Sinks.RollingFile NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/serilog.sinks.rollingfile/index.json).

Check a version:

```bash
offing check pkg:nuget/Serilog.Sinks.RollingFile
```

NuGet marks 8 listed stable version(s) of Serilog.Sinks.RollingFile as deprecated (reasons: Legacy). The publisher's message: "The rolling functionality in this sink has been improved and merged into the Serilog.Sinks.File package. RollingFile will be maintained for the foreseeable future, however File is recommended for new applications."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Serilog.Sinks.RollingFile` |
| Affected versions | `vers:nuget/>=2.0.0\|<=3.3.0` |
| Date from the source | The source gives no day |
| Replacement | Serilog.Sinks.File |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.serilog-sinks-rollingfile.2bcbcbc3184f.deprecated` |

## Sources

- [Serilog.Sinks.RollingFile NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/serilog.sinks.rollingfile/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.serilog-sinks-rollingfile.2bcbcbc3184f.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.serilog-sinks-rollingfile.2bcbcbc3184f.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.serilog-sinks-rollingfile.2bcbcbc3184f.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.serilog-sinks-rollingfile.2bcbcbc3184f.deprecated.html",
      "headline": "Serilog.Sinks.RollingFile is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 8 listed stable version(s) of Serilog.Sinks.RollingFile as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Serilog.Sinks.RollingFile is deprecated on NuGet",
        "identifier": "pkg:nuget/Serilog.Sinks.RollingFile"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Serilog.Sinks.RollingFile NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/serilog.sinks.rollingfile/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.serilog-sinks-rollingfile.2bcbcbc3184f.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.serilog-sinks-rollingfile.2bcbcbc3184f.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Serilog.Sinks.RollingFile?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=2.0.0|\u003c=3.3.0. Source: Serilog.Sinks.RollingFile NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/serilog.sinks.rollingfile/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Serilog.Sinks.RollingFile?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Serilog.Sinks.File"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Serilog.Sinks.RollingFile?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Serilog.Sinks.RollingFile."
          }
        }
      ]
    }
  ]
}
</script>
