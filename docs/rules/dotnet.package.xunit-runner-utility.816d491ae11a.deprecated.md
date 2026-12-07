---
title: "xunit.runner.utility is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 27 listed stable version(s) of xunit.runner.utility as deprecated (reasons: Legacy). The publisher's message: \"This package will only be updated for security issues."
layout: doc
permalink: "/rules/dotnet.package.xunit-runner-utility.816d491ae11a.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.xunit-runner-utility.816d491ae11a.deprecated.html"
image: "/assets/og/dotnet.package.xunit-runner-utility.816d491ae11a.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/dotnet.package.xunit-runner-utility.816d491ae11a.deprecated.json"
---

# xunit.runner.utility is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: xunit.v3.runner.utility. Source: [xunit.runner.utility NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/xunit.runner.utility/index.json).

Check a version:

```bash
offing check pkg:nuget/xunit.runner.utility
```

NuGet marks 27 listed stable version(s) of xunit.runner.utility as deprecated (reasons: Legacy). The publisher's message: "This package will only be updated for security issues. All future feature work has moved onto v3. Guide for migrating from xUnit.net v2 to v3: https://xunit.net/docs/getting-started/v3/migration"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/xunit.runner.utility` |
| Affected versions | `vers:nuget/>=2.0.0\|<=2.9.3` |
| Date from the source | The source gives no day |
| Replacement | xunit.v3.runner.utility |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `dotnet-2` importer |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `dotnet.package.xunit-runner-utility.816d491ae11a.deprecated` |

## Sources

- [xunit.runner.utility NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/xunit.runner.utility/index.json) (accessed 2026-12-05)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.xunit-runner-utility.816d491ae11a.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.xunit-runner-utility.816d491ae11a.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.xunit-runner-utility.816d491ae11a.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.xunit-runner-utility.816d491ae11a.deprecated.html",
      "headline": "xunit.runner.utility is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 27 listed stable version(s) of xunit.runner.utility as deprecated (reasons: Legacy). The publisher's message: \"This package will only be updated for security issues.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "xunit.runner.utility is deprecated on NuGet",
        "identifier": "pkg:nuget/xunit.runner.utility"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "xunit.runner.utility NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/xunit.runner.utility/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.xunit-runner-utility.816d491ae11a.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.xunit-runner-utility.816d491ae11a.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/xunit.runner.utility?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=2.0.0|\u003c=2.9.3. Source: xunit.runner.utility NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/xunit.runner.utility/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/xunit.runner.utility?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "xunit.v3.runner.utility"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/xunit.runner.utility?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/xunit.runner.utility."
          }
        }
      ]
    }
  ]
}
</script>
