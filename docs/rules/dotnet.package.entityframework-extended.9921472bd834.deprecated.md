---
title: "EntityFramework.Extended is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 27 listed stable version(s) of EntityFramework.Extended as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.entityframework-extended.9921472bd834.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.entityframework-extended.9921472bd834.deprecated.html"
image: "/assets/og/dotnet.package.entityframework-extended.9921472bd834.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.entityframework-extended.9921472bd834.deprecated.json"
---

# EntityFramework.Extended is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Z.EntityFramework.Plus.EF6. Source: [EntityFramework.Extended NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/entityframework.extended/index.json).

Check a version:

```bash
offing check pkg:nuget/EntityFramework.Extended
```

NuGet marks 27 listed stable version(s) of EntityFramework.Extended as deprecated (reasons: Legacy). The publisher's message: "## Entity Framework Plus EF6 Package: https://www.nuget.org/packages/Z.EntityFramework.Plus.EF6/ EF Core Package: https://www.nuget.org/packages/Z.EntityFramework.Plus.EFCore/ ## Entity Framework Extensions EF6 Package: https://www.nuget.org/packages/Z.EntityFramework.Extensions/ EF Core Package: https://www.nuget.org/packages/Z.EntityFramework.Extensions.EFCore/"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/EntityFramework.Extended` |
| Affected versions | `vers:nuget/>=0.0.0.1\|<=6.1.0.168` |
| Date from the source | The source gives no day |
| Replacement | Z.EntityFramework.Plus.EF6 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.entityframework-extended.9921472bd834.deprecated` |

## Sources

- [EntityFramework.Extended NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/entityframework.extended/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.entityframework-extended.9921472bd834.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.entityframework-extended.9921472bd834.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.entityframework-extended.9921472bd834.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.entityframework-extended.9921472bd834.deprecated.html",
      "headline": "EntityFramework.Extended is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 27 listed stable version(s) of EntityFramework.Extended as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "EntityFramework.Extended is deprecated on NuGet",
        "identifier": "pkg:nuget/EntityFramework.Extended"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "EntityFramework.Extended NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/entityframework.extended/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.entityframework-extended.9921472bd834.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.entityframework-extended.9921472bd834.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/EntityFramework.Extended?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=0.0.0.1|\u003c=6.1.0.168. Source: EntityFramework.Extended NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/entityframework.extended/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/EntityFramework.Extended?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Z.EntityFramework.Plus.EF6"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/EntityFramework.Extended?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/EntityFramework.Extended."
          }
        }
      ]
    }
  ]
}
</script>
