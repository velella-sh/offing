---
title: "ClientDependency is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 2 listed stable version(s) of ClientDependency as deprecated (reasons: Legacy). The publisher's message: \"This project is no longer maintained."
layout: doc
permalink: "/rules/dotnet.package.clientdependency.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.clientdependency.deprecated.html"
image: "/assets/og/dotnet.package.clientdependency.deprecated.svg"
review_date: "2026-12-13"
last_modified_at: "2026-12-13"
json_twin: "/rules/dotnet.package.clientdependency.deprecated.json"
---

# ClientDependency is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Smidge. Source: [ClientDependency NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/clientdependency/index.json).

Check a version:

```bash
offing check pkg:nuget/ClientDependency
```

NuGet marks 2 listed stable version(s) of ClientDependency as deprecated (reasons: Legacy). The publisher's message: "This project is no longer maintained. The code will remain on GitHub and PRs can be submitted and accepted but there will be no active contributions from the maintainers of this project. It is highly recommended to move off of .NET Framework and onto .NET Core and if runtime bundling/minification is required, than Smidge is a maintained library that can do that."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/ClientDependency` |
| Affected versions | `vers:nuget/>=1.9.9\|<=1.9.10` |
| Date from the source | The source gives no day |
| Replacement | Smidge |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-13 by ebb-gates@15, drafted by the `dotnet-2` importer |
| Review due | 2027-03-13 (90 days after the last review) |
| Rule ID | `dotnet.package.clientdependency.deprecated` |

## Sources

- [ClientDependency NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/clientdependency/index.json) (accessed 2026-12-13)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.clientdependency.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.clientdependency.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.clientdependency.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.clientdependency.deprecated.html",
      "headline": "ClientDependency is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 2 listed stable version(s) of ClientDependency as deprecated (reasons: Legacy). The publisher's message: \"This project is no longer maintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-13",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "ClientDependency is deprecated on NuGet",
        "identifier": "pkg:nuget/ClientDependency"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "ClientDependency NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/clientdependency/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.clientdependency.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.clientdependency.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/ClientDependency?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.9.9|\u003c=1.9.10. Source: ClientDependency NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/clientdependency/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/ClientDependency?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Smidge"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/ClientDependency?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/ClientDependency."
          }
        }
      ]
    }
  ]
}
</script>
