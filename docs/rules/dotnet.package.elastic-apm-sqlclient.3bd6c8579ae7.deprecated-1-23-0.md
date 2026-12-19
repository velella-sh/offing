---
title: "Elastic.Apm.SqlClient is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 1 listed stable version(s) of Elastic.Apm.SqlClient as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.elastic-apm-sqlclient.3bd6c8579ae7.deprecated-1-23-0.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.elastic-apm-sqlclient.3bd6c8579ae7.deprecated-1-23-0.html"
image: "/assets/og/dotnet.package.elastic-apm-sqlclient.3bd6c8579ae7.deprecated-1-23-0.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/dotnet.package.elastic-apm-sqlclient.3bd6c8579ae7.deprecated-1-23-0.json"
---

# Elastic.Apm.SqlClient is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Elastic.Apm. Source: [Elastic.Apm.SqlClient NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/elastic.apm.sqlclient/index.json).

Check a version:

```bash
offing check pkg:nuget/Elastic.Apm.SqlClient
```

NuGet marks 1 listed stable version(s) of Elastic.Apm.SqlClient as deprecated (reasons: Legacy). The publisher's message: "The functionality offered by this package now ships as part of Elastic.Apm since 1.24.0."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Elastic.Apm.SqlClient` |
| Affected versions | `vers:nuget/1.23.0` |
| Date from the source | The source gives no day |
| Replacement | Elastic.Apm |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-14 by ebb-gates@17, drafted by the `dotnet-2` importer |
| Review due | 2027-03-14 (90 days after the last review) |
| Rule ID | `dotnet.package.elastic-apm-sqlclient.3bd6c8579ae7.deprecated-1-23-0` |

## Sources

- [Elastic.Apm.SqlClient NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/elastic.apm.sqlclient/index.json) (accessed 2026-12-14)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.elastic-apm-sqlclient.3bd6c8579ae7.deprecated-1-23-0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.elastic-apm-sqlclient.3bd6c8579ae7.deprecated-1-23-0.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.elastic-apm-sqlclient.3bd6c8579ae7.deprecated-1-23-0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.elastic-apm-sqlclient.3bd6c8579ae7.deprecated-1-23-0.html",
      "headline": "Elastic.Apm.SqlClient is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 1 listed stable version(s) of Elastic.Apm.SqlClient as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Elastic.Apm.SqlClient is deprecated on NuGet",
        "identifier": "pkg:nuget/Elastic.Apm.SqlClient"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Elastic.Apm.SqlClient NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/elastic.apm.sqlclient/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.elastic-apm-sqlclient.3bd6c8579ae7.deprecated-1-23-0.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.elastic-apm-sqlclient.3bd6c8579ae7.deprecated-1-23-0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Elastic.Apm.SqlClient?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/1.23.0. Source: Elastic.Apm.SqlClient NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/elastic.apm.sqlclient/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Elastic.Apm.SqlClient?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Elastic.Apm"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Elastic.Apm.SqlClient?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Elastic.Apm.SqlClient."
          }
        }
      ]
    }
  ]
}
</script>
