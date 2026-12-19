---
title: "GraphQL.Common is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 4 listed stable version(s) of GraphQL.Common as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.graphql-common.454ca3006001.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.graphql-common.454ca3006001.deprecated.html"
image: "/assets/og/dotnet.package.graphql-common.454ca3006001.deprecated.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/dotnet.package.graphql-common.454ca3006001.deprecated.json"
---

# GraphQL.Common is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: GraphQL.Primitives. Source: [GraphQL.Common NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/graphql.common/index.json).

Check a version:

```bash
offing check pkg:nuget/GraphQL.Common
```

NuGet marks 4 listed stable version(s) of GraphQL.Common as deprecated (reasons: Legacy).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/GraphQL.Common` |
| Affected versions | `vers:nuget/>=1.0.0\|<=1.0.3` |
| Date from the source | The source gives no day |
| Replacement | GraphQL.Primitives |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-14 by ebb-gates@17, drafted by the `dotnet-2` importer |
| Review due | 2027-03-14 (90 days after the last review) |
| Rule ID | `dotnet.package.graphql-common.454ca3006001.deprecated` |

## Sources

- [GraphQL.Common NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/graphql.common/index.json) (accessed 2026-12-14)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.graphql-common.454ca3006001.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.graphql-common.454ca3006001.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.graphql-common.454ca3006001.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.graphql-common.454ca3006001.deprecated.html",
      "headline": "GraphQL.Common is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 4 listed stable version(s) of GraphQL.Common as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "GraphQL.Common is deprecated on NuGet",
        "identifier": "pkg:nuget/GraphQL.Common"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "GraphQL.Common NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/graphql.common/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.graphql-common.454ca3006001.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.graphql-common.454ca3006001.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/GraphQL.Common?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.0|\u003c=1.0.3. Source: GraphQL.Common NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/graphql.common/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/GraphQL.Common?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "GraphQL.Primitives"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/GraphQL.Common?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/GraphQL.Common."
          }
        }
      ]
    }
  ]
}
</script>
