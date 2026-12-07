---
title: ".NET 11 reaches end of support on 2028-11-14 — dates, impact, migration"
description: ".NET 11 (Standard Term Support) is scheduled to reach end of support on 2028-11-14 per the official .NET support policy."
layout: doc
permalink: "/rules/dotnet.runtime.end-of-support-11.0.html"
canonical_url: "https://velella.sh/offing/rules/dotnet.runtime.end-of-support-11.0.html"
image: "/assets/og/dotnet.runtime.end-of-support-11.0.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/dotnet.runtime.end-of-support-11.0.json"
---

# .NET 11 reaches end of support on 2028-11-14

**Scheduled end of life** as of 2028-11-14. Replacement: .NET 10 (LTS), or the newest supported LTS release. Source: [.NET and .NET Core official support policy](https://dotnet.microsoft.com/platform/support/policy/dotnet-core).

Check a version:

```bash
offing check pkg:generic/dotnet
```

.NET 11 (Standard Term Support) is scheduled to reach end of support on 2028-11-14 per the official .NET support policy. Microsoft will stop shipping security and quality fixes for that line after that date.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `dotnet` |
| Component | `pkg:generic/dotnet` |
| Affected versions | `vers:semver/>=11.0.0\|<11.1.0` |
| Date from the source | 2028-11-14 |
| Replacement | .NET 10 (LTS), or the newest supported LTS release |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-12-06 by unreviewed |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `dotnet.runtime.end-of-support-11.0` |

## Sources

- [.NET and .NET Core official support policy](https://dotnet.microsoft.com/platform/support/policy/dotnet-core) (accessed 2026-12-06)
- [.NET Core releases index](https://raw.githubusercontent.com/dotnet/core/main/release-notes/releases-index.json) (accessed 2026-12-06)

## Migration

**Constraints**

- Move the project files, global.json, CI images, and container base images to the same release line; a mix hides the old runtime.
- Read the breaking-changes list of each release between the old and new line before raising the target.
- This line is still supported today; the rule is a warning ahead of the announced date, so plan the move before it.

**Steps**

1. **Raise the target framework.** Change the reported TargetFramework (or TargetFrameworks entry) from the 11.0 line to a supported LTS line (see the replacement), for example net10.0.
2. **Raise the SDK pin.** Update the sdk version in global.json to an SDK of the same supported line, or remove the pin if the repository does not need one.
3. **Align CI and container images.** Update setup-dotnet versions in CI and the mcr.microsoft.com/dotnet images in Dockerfiles to the new line.

**Verification**

- `dotnet --list-sdks && dotnet --list-runtimes`: Confirm the SDK and runtime in use are the intended supported release.
- `dotnet build && dotnet test`: Build and test every project on the new target.

## Detected by

The `dotnet` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [.NET Core 1.0 is no longer supported](dotnet.runtime.end-of-support-1.0.html)
- [.NET Core 1.1 is no longer supported](dotnet.runtime.end-of-support-1.1.html)
- [.NET 10 reaches end of support on 2028-11-14](dotnet.runtime.end-of-support-10.0.html)
- [.NET Core 2.0 is no longer supported](dotnet.runtime.end-of-support-2.0.html)
- [.NET Core 2.1 is no longer supported](dotnet.runtime.end-of-support-2.1.html)
- [.NET Core 2.2 is no longer supported](dotnet.runtime.end-of-support-2.2.html)
- [.NET Core 3.0 is no longer supported](dotnet.runtime.end-of-support-3.0.html)
- [.NET Core 3.1 is no longer supported](dotnet.runtime.end-of-support-3.1.html)
- [.NET 5 is no longer supported](dotnet.runtime.end-of-support-5.0.html)
- [.NET 6 is no longer supported](dotnet.runtime.end-of-support-6.0.html)
- [.NET 7 is no longer supported](dotnet.runtime.end-of-support-7.0.html)
- [.NET 8 is no longer supported](dotnet.runtime.end-of-support-8.0.html)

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

This page is generated from [`registry/dotnet.json`](https://github.com/velella-sh/offing/blob/main/registry/dotnet.json), rule `dotnet.runtime.end-of-support-11.0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/dotnet.runtime.end-of-support-11.0.html",
      "url": "https://velella.sh/offing/rules/dotnet.runtime.end-of-support-11.0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/dotnet.runtime.end-of-support-11.0.html",
      "headline": ".NET 11 reaches end of support on 2028-11-14 — dates, impact, migration",
      "description": ".NET 11 (Standard Term Support) is scheduled to reach end of support on 2028-11-14 per the official .NET support policy.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "dotnet",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": ".NET 11 reaches end of support on 2028-11-14",
        "identifier": "pkg:generic/dotnet"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": ".NET and .NET Core official support policy",
          "url": "https://dotnet.microsoft.com/platform/support/policy/dotnet-core"
        },
        {
          "@type": "CreativeWork",
          "name": ".NET Core releases index",
          "url": "https://raw.githubusercontent.com/dotnet/core/main/release-notes/releases-index.json"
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
      "@id": "https://velella.sh/offing/rules/dotnet.runtime.end-of-support-11.0.html#faq",
      "url": "https://velella.sh/offing/rules/dotnet.runtime.end-of-support-11.0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/dotnet?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2028-11-14. Affected versions: vers:semver/>=11.0.0|\u003c11.1.0. Source: .NET and .NET Core official support policy (https://dotnet.microsoft.com/platform/support/policy/dotnet-core)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/dotnet?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": ".NET 10 (LTS), or the newest supported LTS release"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/dotnet?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/dotnet."
          }
        }
      ]
    }
  ]
}
</script>
