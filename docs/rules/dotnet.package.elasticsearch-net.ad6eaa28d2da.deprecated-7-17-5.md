---
title: "Elasticsearch.Net is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 1 listed stable version(s) of Elasticsearch.Net as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.elasticsearch-net.ad6eaa28d2da.deprecated-7-17-5.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.elasticsearch-net.ad6eaa28d2da.deprecated-7-17-5.html"
image: "/assets/og/dotnet.package.elasticsearch-net.ad6eaa28d2da.deprecated-7-17-5.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/dotnet.package.elasticsearch-net.ad6eaa28d2da.deprecated-7-17-5.json"
---

# Elasticsearch.Net is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Elastic.Clients.Elasticsearch. Source: [Elasticsearch.Net on NuGet (deprecation metadata)](https://www.nuget.org/packages/Elasticsearch.Net/7.17.5).

Check a version:

```bash
offing check pkg:nuget/Elasticsearch.Net
```

NuGet marks 1 listed stable version(s) of Elasticsearch.Net as deprecated (reasons: Legacy). The publisher's message: "Elasticsearch.Net goes end of life at the end of the year and will no longer be maintained after this date. Please consider migrating to the new client."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Elasticsearch.Net` |
| Affected versions | `vers:nuget/7.17.5` |
| Date from the source | The source gives no day |
| Replacement | Elastic.Clients.Elasticsearch |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-14 by ebb-gates@17, drafted by the `dotnet-2` importer |
| Review due | 2027-03-14 (90 days after the last review) |
| Rule ID | `dotnet.package.elasticsearch-net.ad6eaa28d2da.deprecated-7-17-5` |

## Sources

- [Elasticsearch.Net on NuGet (deprecation metadata)](https://www.nuget.org/packages/Elasticsearch.Net/7.17.5) (accessed 2026-12-14)
- [Elasticsearch.Net NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/elasticsearch.net/index.json) (accessed 2026-12-14)
- [Elasticsearch.Net NuGet registration page containing 7.17.5](https://api.nuget.org/v3/registration5-gz-semver2/elasticsearch.net/page/7.4.2/7.17.5.json) (accessed 2026-12-14)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.elasticsearch-net.ad6eaa28d2da.deprecated-7-17-5`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.elasticsearch-net.ad6eaa28d2da.deprecated-7-17-5.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.elasticsearch-net.ad6eaa28d2da.deprecated-7-17-5.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.elasticsearch-net.ad6eaa28d2da.deprecated-7-17-5.html",
      "headline": "Elasticsearch.Net is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 1 listed stable version(s) of Elasticsearch.Net as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Elasticsearch.Net is deprecated on NuGet",
        "identifier": "pkg:nuget/Elasticsearch.Net"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Elasticsearch.Net on NuGet (deprecation metadata)",
          "url": "https://www.nuget.org/packages/Elasticsearch.Net/7.17.5"
        },
        {
          "@type": "CreativeWork",
          "name": "Elasticsearch.Net NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/elasticsearch.net/index.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Elasticsearch.Net NuGet registration page containing 7.17.5",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/elasticsearch.net/page/7.4.2/7.17.5.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.elasticsearch-net.ad6eaa28d2da.deprecated-7-17-5.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.elasticsearch-net.ad6eaa28d2da.deprecated-7-17-5.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Elasticsearch.Net?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/7.17.5. Source: Elasticsearch.Net on NuGet (deprecation metadata) (https://www.nuget.org/packages/Elasticsearch.Net/7.17.5)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Elasticsearch.Net?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Elastic.Clients.Elasticsearch"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Elasticsearch.Net?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Elasticsearch.Net."
          }
        }
      ]
    }
  ]
}
</script>
