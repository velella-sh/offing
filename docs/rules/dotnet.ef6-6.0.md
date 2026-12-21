---
title: "Entity Framework 6.0 is unsupported — dates, impact, migration"
description: "Microsoft lists the Entity Framework 6.0 NuGet line as unsupported and gives no effective cutoff day."
layout: doc
permalink: "/rules/dotnet.ef6-6.0.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.ef6-6.0.html"
image: "/assets/og/dotnet.ef6-6.0.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/dotnet.ef6-6.0.json"
---

# Entity Framework 6.0 is unsupported

**End of support.** The source gives no day. Source: [Entity Framework Support Policies](https://raw.githubusercontent.com/dotnet/EntityFramework.Docs/live/entity-framework/efcore-and-ef6/support.md).

Check a version:

```bash
offing check pkg:nuget/EntityFramework
```

Microsoft lists the Entity Framework 6.0 NuGet line as unsupported and gives no effective cutoff day.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/EntityFramework` |
| Affected versions | `vers:nuget/>=6.0.0\|<6.1.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-19 |
| Reviewed | 2026-12-19 by ebb-gates@21, drafted by the `contrib` importer |
| Review due | 2027-03-19 (90 days after the last review) |
| Rule ID | `dotnet.ef6-6.0` |

## Sources

- [Entity Framework Support Policies](https://raw.githubusercontent.com/dotnet/EntityFramework.Docs/live/entity-framework/efcore-and-ef6/support.md) (accessed 2026-12-19)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Entity Framework 6.1 is unsupported](dotnet.ef6-6.1.html)
- [Entity Framework 6.2 is unsupported](dotnet.ef6-6.2.html)
- [Entity Framework 6.3 is unsupported](dotnet.ef6-6.3.html)
- [Entity Framework 6.4 is unsupported](dotnet.ef6-6.4.html)

### Same ecosystem

- [BinaryFormatter serialization methods are obsolete](dotnet.api.binaryformatter.deprecated.html)
- [The in-box BinaryFormatter implementation is removed](dotnet.api.binaryformatter.removed.html)
- [ABCpdf is deprecated on NuGet](dotnet.package.abcpdf.deprecated-12-5-0.html)
- [akavache.core is deprecated on NuGet](dotnet.package.akavache-core.eb0a140efd7f.deprecated-10-2-41.html)
- [Akka is deprecated on NuGet](dotnet.package.akka.deprecated-1-5-29.html)
- [Akka is deprecated on NuGet](dotnet.package.akka.deprecated-1-5-35.html)
- [Angular.UI.Bootstrap is deprecated on NuGet](dotnet.package.angular-ui-bootstrap.1d0803d60a2e.deprecated.html)
- [Anthropic is deprecated on NuGet](dotnet.package.anthropic.deprecated-0-1-0.html)


## Data

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.ef6-6.0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.ef6-6.0.html",
      "url": "https://velella.sh/offing/rules/dotnet.ef6-6.0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.ef6-6.0.html",
      "headline": "Entity Framework 6.0 is unsupported — dates, impact, migration",
      "description": "Microsoft lists the Entity Framework 6.0 NuGet line as unsupported and gives no effective cutoff day.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "end-of-support",
        "dotnet",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Entity Framework 6.0 is unsupported",
        "identifier": "pkg:nuget/EntityFramework"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Entity Framework Support Policies",
          "url": "https://raw.githubusercontent.com/dotnet/EntityFramework.Docs/live/entity-framework/efcore-and-ef6/support.md"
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
      "@id": "https://velella.sh/offing/rules/dotnet.ef6-6.0.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.ef6-6.0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/EntityFramework?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support. The source gives no day. Affected versions: vers:nuget/>=6.0.0|\u003c6.1.0-0. Source: Entity Framework Support Policies (https://raw.githubusercontent.com/dotnet/EntityFramework.Docs/live/entity-framework/efcore-and-ef6/support.md)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/EntityFramework?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/EntityFramework."
          }
        }
      ]
    }
  ]
}
</script>
