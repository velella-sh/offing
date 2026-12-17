---
title: "ConfigCat.Client is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 18 listed stable version(s) of ConfigCat.Client as deprecated (reasons: Other). The publisher's message: \"The package versions under v4.0.36 will stop working after October 1st, 2023."
layout: doc
permalink: "/rules/dotnet.package.configcat-client.550283e8d6aa.deprecated-1-1-2.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.configcat-client.550283e8d6aa.deprecated-1-1-2.html"
image: "/assets/og/dotnet.package.configcat-client.550283e8d6aa.deprecated-1-1-2.svg"
review_date: "2026-12-13"
last_modified_at: "2026-12-13"
json_twin: "/rules/dotnet.package.configcat-client.550283e8d6aa.deprecated-1-1-2.json"
---

# ConfigCat.Client is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: ConfigCat.Client. Source: [ConfigCat.Client NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/configcat.client/index.json).

Check a version:

```bash
offing check pkg:nuget/ConfigCat.Client
```

NuGet marks 18 listed stable version(s) of ConfigCat.Client as deprecated (reasons: Other). The publisher's message: "The package versions under v4.0.36 will stop working after October 1st, 2023. Please update them to the latest."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/ConfigCat.Client` |
| Affected versions | `vers:nuget/>=1.1.2\|<=3.2.28` |
| Date from the source | The source gives no day |
| Replacement | ConfigCat.Client |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-13 by ebb-gates@15, drafted by the `dotnet-2` importer |
| Review due | 2027-03-13 (90 days after the last review) |
| Rule ID | `dotnet.package.configcat-client.550283e8d6aa.deprecated-1-1-2` |

## Sources

- [ConfigCat.Client NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/configcat.client/index.json) (accessed 2026-12-13)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.configcat-client.550283e8d6aa.deprecated-1-1-2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.configcat-client.550283e8d6aa.deprecated-1-1-2.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.configcat-client.550283e8d6aa.deprecated-1-1-2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.configcat-client.550283e8d6aa.deprecated-1-1-2.html",
      "headline": "ConfigCat.Client is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 18 listed stable version(s) of ConfigCat.Client as deprecated (reasons: Other). The publisher's message: \"The package versions under v4.0.36 will stop working after October 1st, 2023.",
      "inLanguage": "en",
      "dateModified": "2026-12-13",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "ConfigCat.Client is deprecated on NuGet",
        "identifier": "pkg:nuget/ConfigCat.Client"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "ConfigCat.Client NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/configcat.client/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.configcat-client.550283e8d6aa.deprecated-1-1-2.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.configcat-client.550283e8d6aa.deprecated-1-1-2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/ConfigCat.Client?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.1.2|\u003c=3.2.28. Source: ConfigCat.Client NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/configcat.client/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/ConfigCat.Client?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "ConfigCat.Client"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/ConfigCat.Client?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/ConfigCat.Client."
          }
        }
      ]
    }
  ]
}
</script>
