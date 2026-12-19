---
title: "FAKE is deprecated on NuGet (>=1.46.1|<=5.8.4) — dates, impact, migration"
description: "NuGet marks 818 listed stable version(s) of FAKE as deprecated (reasons: Legacy). The publisher's message: \"Please use local or global tools and follow the migration guide…"
layout: doc
permalink: "/rules/dotnet.package.fake.deprecated-1-46-1.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.fake.deprecated-1-46-1.html"
image: "/assets/og/dotnet.package.fake.deprecated-1-46-1.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/dotnet.package.fake.deprecated-1-46-1.json"
---

# FAKE is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: fake-cli. Source: [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/1.0.0-alpha-10/1.66.1.json).

Check a version:

```bash
offing check pkg:nuget/FAKE
```

NuGet marks 818 listed stable version(s) of FAKE as deprecated (reasons: Legacy). The publisher's message: "Please use local or global tools and follow the migration guide https://fake.build/fake-migrate-to-fake-5.html"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/FAKE` |
| Affected versions | `vers:nuget/>=1.46.1\|<=5.8.4` |
| Date from the source | The source gives no day |
| Replacement | fake-cli |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-14 by ebb-gates@17, drafted by the `dotnet-2` importer |
| Review due | 2027-03-14 (90 days after the last review) |
| Rule ID | `dotnet.package.fake.deprecated-1-46-1` |

## Sources

- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/1.0.0-alpha-10/1.66.1.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/1.66.2/1.74.50.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/1.74.51/1.74.146.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/1.74.147/1.74.239.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/1.74.241/2.0.83-alpha.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/2.1.750-alpha/2.3.41-alpha.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/2.3.43-alpha/2.5.31-alpha.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/2.5.32-alpha/2.7.0.24-alpha.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/2.7.0.25-alpha/2.9.24-alpha.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/2.9.26-alpha/2.11.22-alpha.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/2.11.25-alpha/3.0.0-alpha5.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/3.0.0-alpha6/3.7.4.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/3.7.5/3.18.1.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/3.18.2/3.34.7.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/3.35.0/4.9.3.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/4.9.5/4.23.5.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/4.23.6/4.44.3.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/4.44.4/4.64.12.json) (accessed 2026-12-14)
- [FAKE NuGet registration page](https://api.nuget.org/v3/registration5-gz-semver2/fake/page/4.64.13/5.16.0.json) (accessed 2026-12-14)

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [FAKE is deprecated on NuGet](dotnet.package.fake.deprecated-5-16-0.html)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.fake.deprecated-1-46-1`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.fake.deprecated-1-46-1.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.fake.deprecated-1-46-1.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.fake.deprecated-1-46-1.html",
      "headline": "FAKE is deprecated on NuGet (>=1.46.1|\u003c=5.8.4) — dates, impact, migration",
      "description": "NuGet marks 818 listed stable version(s) of FAKE as deprecated (reasons: Legacy). The publisher's message: \"Please use local or global tools and follow the migration guide…",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "FAKE is deprecated on NuGet",
        "identifier": "pkg:nuget/FAKE"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/1.0.0-alpha-10/1.66.1.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/1.66.2/1.74.50.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/1.74.51/1.74.146.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/1.74.147/1.74.239.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/1.74.241/2.0.83-alpha.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/2.1.750-alpha/2.3.41-alpha.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/2.3.43-alpha/2.5.31-alpha.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/2.5.32-alpha/2.7.0.24-alpha.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/2.7.0.25-alpha/2.9.24-alpha.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/2.9.26-alpha/2.11.22-alpha.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/2.11.25-alpha/3.0.0-alpha5.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/3.0.0-alpha6/3.7.4.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/3.7.5/3.18.1.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/3.18.2/3.34.7.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/3.35.0/4.9.3.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/4.9.5/4.23.5.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/4.23.6/4.44.3.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/4.44.4/4.64.12.json"
        },
        {
          "@type": "CreativeWork",
          "name": "FAKE NuGet registration page",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/fake/page/4.64.13/5.16.0.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.fake.deprecated-1-46-1.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.fake.deprecated-1-46-1.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/FAKE?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.46.1|\u003c=5.8.4. Source: FAKE NuGet registration page (https://api.nuget.org/v3/registration5-gz-semver2/fake/page/1.0.0-alpha-10/1.66.1.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/FAKE?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "fake-cli"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/FAKE?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/FAKE."
          }
        }
      ]
    }
  ]
}
</script>
