---
title: "LaunchDarkly.JsonStream is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 7 listed stable version(s) of LaunchDarkly.JsonStream as deprecated (reasons: Legacy, Other)."
layout: doc
permalink: "/rules/dotnet.package.launchdarkly-jsonstream.04c45a44f13c.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.launchdarkly-jsonstream.04c45a44f13c.deprecated.html"
image: "/assets/og/dotnet.package.launchdarkly-jsonstream.04c45a44f13c.deprecated.svg"
review_date: "2026-12-16"
last_modified_at: "2026-12-16"
json_twin: "/rules/dotnet.package.launchdarkly-jsonstream.04c45a44f13c.deprecated.json"
---

# LaunchDarkly.JsonStream is deprecated on NuGet

**Deprecated.** The source gives no day. Source: [LaunchDarkly.JsonStream NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/launchdarkly.jsonstream/index.json).

Check a version:

```bash
offing check pkg:nuget/LaunchDarkly.JsonStream
```

NuGet marks 7 listed stable version(s) of LaunchDarkly.JsonStream as deprecated (reasons: Legacy, Other). The publisher's message: "The package is no longer used by LaunchDarkly and is no longer maintained."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/LaunchDarkly.JsonStream` |
| Affected versions | `vers:nuget/>=1.0.0\|<=1.1.2` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-16 by ebb-gates@18, drafted by the `dotnet-2` importer |
| Review due | 2027-03-16 (90 days after the last review) |
| Rule ID | `dotnet.package.launchdarkly-jsonstream.04c45a44f13c.deprecated` |

## Sources

- [LaunchDarkly.JsonStream NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/launchdarkly.jsonstream/index.json) (accessed 2026-12-16)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.launchdarkly-jsonstream.04c45a44f13c.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.launchdarkly-jsonstream.04c45a44f13c.deprecated.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.launchdarkly-jsonstream.04c45a44f13c.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.launchdarkly-jsonstream.04c45a44f13c.deprecated.html",
      "headline": "LaunchDarkly.JsonStream is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 7 listed stable version(s) of LaunchDarkly.JsonStream as deprecated (reasons: Legacy, Other).",
      "inLanguage": "en",
      "dateModified": "2026-12-16",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "LaunchDarkly.JsonStream is deprecated on NuGet",
        "identifier": "pkg:nuget/LaunchDarkly.JsonStream"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "LaunchDarkly.JsonStream NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/launchdarkly.jsonstream/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.launchdarkly-jsonstream.04c45a44f13c.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.launchdarkly-jsonstream.04c45a44f13c.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/LaunchDarkly.JsonStream?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=1.0.0|\u003c=1.1.2. Source: LaunchDarkly.JsonStream NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/launchdarkly.jsonstream/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/LaunchDarkly.JsonStream?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/LaunchDarkly.JsonStream."
          }
        }
      ]
    }
  ]
}
</script>
