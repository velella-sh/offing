---
title: "Mail.dll is deprecated on NuGet — dates, impact, migration"
description: "NuGet marks 4 listed stable version(s) of Mail.dll as deprecated (reasons: Other). The publisher's message: \"Please update to the latest version\""
layout: doc
permalink: "/rules/dotnet.package.mail-dll.d636e46cd716.deprecated-3-0-23002-841.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.package.mail-dll.d636e46cd716.deprecated-3-0-23002-841.html"
image: "/assets/og/dotnet.package.mail-dll.d636e46cd716.deprecated-3-0-23002-841.svg"
review_date: "2026-12-16"
last_modified_at: "2026-12-16"
json_twin: "/rules/dotnet.package.mail-dll.d636e46cd716.deprecated-3-0-23002-841.json"
---

# Mail.dll is deprecated on NuGet

**Deprecated.** The source gives no day. Replacement: Mail.dll. Source: [Mail.dll NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/mail.dll/index.json).

Check a version:

```bash
offing check pkg:nuget/Mail.dll
```

NuGet marks 4 listed stable version(s) of Mail.dll as deprecated (reasons: Other). The publisher's message: "Please update to the latest version"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `dotnet` |
| Component | `pkg:nuget/Mail.dll` |
| Affected versions | `vers:nuget/>=3.0.23002.841\|<=3.0.23283.1813` |
| Date from the source | The source gives no day |
| Replacement | Mail.dll |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-16 by ebb-gates@18, drafted by the `dotnet-2` importer |
| Review due | 2027-03-16 (90 days after the last review) |
| Rule ID | `dotnet.package.mail-dll.d636e46cd716.deprecated-3-0-23002-841` |

## Sources

- [Mail.dll NuGet registration](https://api.nuget.org/v3/registration5-gz-semver2/mail.dll/index.json) (accessed 2026-12-16)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.package.mail-dll.d636e46cd716.deprecated-3-0-23002-841`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.package.mail-dll.d636e46cd716.deprecated-3-0-23002-841.html",
      "url": "https://velella.sh/offing/rules/dotnet.package.mail-dll.d636e46cd716.deprecated-3-0-23002-841.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.package.mail-dll.d636e46cd716.deprecated-3-0-23002-841.html",
      "headline": "Mail.dll is deprecated on NuGet — dates, impact, migration",
      "description": "NuGet marks 4 listed stable version(s) of Mail.dll as deprecated (reasons: Other). The publisher's message: \"Please update to the latest version\"",
      "inLanguage": "en",
      "dateModified": "2026-12-16",
      "keywords": [
        "deprecated",
        "dotnet",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Mail.dll is deprecated on NuGet",
        "identifier": "pkg:nuget/Mail.dll"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Mail.dll NuGet registration",
          "url": "https://api.nuget.org/v3/registration5-gz-semver2/mail.dll/index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.package.mail-dll.d636e46cd716.deprecated-3-0-23002-841.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.package.mail-dll.d636e46cd716.deprecated-3-0-23002-841.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:nuget/Mail.dll?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:nuget/>=3.0.23002.841|\u003c=3.0.23283.1813. Source: Mail.dll NuGet registration (https://api.nuget.org/v3/registration5-gz-semver2/mail.dll/index.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:nuget/Mail.dll?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Mail.dll"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:nuget/Mail.dll?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:nuget/Mail.dll."
          }
        }
      ]
    }
  ]
}
</script>
