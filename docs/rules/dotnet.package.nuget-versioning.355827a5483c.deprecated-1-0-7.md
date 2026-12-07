---
title: "NuGet.Versioning is deprecated on NuGet (>=1.0.7|<=4.9.6%2Ba32bce39889f724fbd11cf… 61dab464 — dates, impact, migration"
description: "NuGet marks 15 listed stable version(s) of NuGet.Versioning as deprecated (reasons: Legacy)."
layout: doc
permalink: "/rules/dotnet.package.nuget-versioning.355827a5483c.deprecated-1-0-7.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.nuget-versioning.355827a5483c.deprecated-1-0-7.html"
image: "/assets/og/dotnet.package.nuget-versioning.355827a5483c.deprecated-1-0-7.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.nuget-versioning.355827a5483c.deprecated-1-0-7.json"
---

# NuGet.Versioning is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [NuGet.Versioning NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/nuget.versioning/page/0.1.0-alpha/4.8.0-rtm.5362.json).

Check a version:

```bash
offing check pkg:nuget/NuGet.Versioning
```

NuGet marks 15 listed stable version(s) of NuGet.Versioning as deprecated (reasons: Legacy). The publisher's message: "You can learn more about NuGet Client SDK support policy from https://learn.microsoft.com/nuget/reference/nuget-client-sdk."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/NuGet.Versioning` |
| Affected versions | `vers:nuget/>=1.0.7\|<=4.9.6%2Ba32bce39889f724fbd11cfd12e946f802168b583` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.nuget-versioning.355827a5483c.deprecated-1-0-7` |

## Sources

- [NuGet.Versioning NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/nuget.versioning/page/0.1.0-alpha/4.8.0-rtm.5362.json) (accessed 2026-12-05)
- [NuGet.Versioning NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/nuget.versioning/page/4.8.0/6.0.3-rc.1.json) (accessed 2026-12-05)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [NuGet.Versioning is deprecated on NuGet](dotnet.package.nuget-versioning.355827a5483c.deprecated-5-0-2-971e4d1beed0771b1a469a8cd9267eb3d1a887be.html)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.nuget-versioning.355827a5483c.deprecated-1-0-7`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.nuget-versioning.355827a5483c.deprecated-1-0-7.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.nuget-versioning.355827a5483c.deprecated-1-0-7.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.nuget-versioning.355827a5483c.deprecated-1-0-7.html",
      "headline": "NuGet.Versioning is deprecated on NuGet (>=1.0.7|\u003c=4.9.6%2Ba32bce39889f724fbd11cf… 61dab464 — dates, impact, migration",
      "description": "NuGet marks 15 listed stable version(s) of NuGet.Versioning as deprecated (reasons: Legacy).",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "NuGet.Versioning is deprecated on NuGet",
        "identifier": "pkg:nuget/NuGet.Versioning"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "NuGet.Versioning NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/nuget.versioning/page/0.1.0-alpha/4.8.0-rtm.5362.json"
        },
        {
          "@type": "CreativeWork",
          "name": "NuGet.Versioning NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/nuget.versioning/page/4.8.0/6.0.3-rc.1.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.nuget-versioning.355827a5483c.deprecated-1-0-7.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.nuget-versioning.355827a5483c.deprecated-1-0-7.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/NuGet.Versioning?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.7|\u003c=4.9.6%2Ba32bce39889f724fbd11cfd12e946f802168b583. Source: NuGet.Versioning NuGet registration page (https://api.nuget.org/v3/registration5-gz-semver2/nuget.versioning/page/0.1.0-alpha/4.8.0-rtm.5362.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/NuGet.Versioning?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/NuGet.Versioning."
          }
        }
      ]
    }
  ]
}
</script>
