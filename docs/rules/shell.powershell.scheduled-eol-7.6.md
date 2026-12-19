---
title: "PowerShell 7.6 LTS reaches end of support on 2028-11-14 — dates, impact, migration"
description: "Microsoft's PowerShell support lifecycle states that PowerShell 7.6 LTS is supported until November 14, 2028."
layout: doc
permalink: "/rules/shell.powershell.scheduled-eol-7.6.html"
canonical_url: "https://velella.sh/offing/rules/shell.powershell.scheduled-eol-7.6.html"
image: "/assets/og/shell.powershell.scheduled-eol-7.6.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/shell.powershell.scheduled-eol-7.6.json"
---

# PowerShell 7.6 LTS reaches end of support on 2028-11-14

**Scheduled end of life** as of 2028-11-14. Replacement: A newer supported PowerShell release when available. Source: [PowerShell support lifecycle](https://learn.microsoft.com/powershell/scripting/install/powershell-support-lifecycle).

Check a version:

```bash
offing check pkg:github/powershell/powershell
```

Microsoft's PowerShell support lifecycle states that PowerShell 7.6 LTS is supported until November 14, 2028.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `shell` |
| Component | `pkg:github/powershell/powershell` |
| Affected versions | `vers:semver/>=7.6.0\|<7.7.0-0` |
| Date from the source | 2028-11-14 |
| Replacement | A newer supported PowerShell release when available |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `shell.powershell.scheduled-eol-7.6` |

## Sources

- [PowerShell support lifecycle](https://learn.microsoft.com/powershell/scripting/install/powershell-support-lifecycle) (accessed 2026-12-06)
- [PowerShell support lifecycle (MicrosoftDocs/PowerShell-Docs)](https://raw.githubusercontent.com/MicrosoftDocs/PowerShell-Docs/0c1f3090b1f33a1bfb99510ffbfa2b724f4911d8/reference/docs-conceptual/install/PowerShell-Support-Lifecycle.md) (accessed 2026-12-06)

## Migration

**Constraints**

- Plan to upgrade PowerShell 7.6 LTS to the succeeding LTS release before November 14, 2028.

**Steps**

1. **Plan the PowerShell 7.6 upgrade.** Track the succeeding PowerShell LTS release and update scripts, module manifests, and container tags before 2028-11-14.

**Verification**

- `pwsh -NoProfile -Command "$PSVersionTable"`: Confirm the active PowerShell version and edition.

## Detected by

The `shell` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [PowerShell 6.x is no longer supported](shell.powershell.end-of-life-6.html)
- [PowerShell 7.0 (LTS) is no longer supported](shell.powershell.end-of-life-7.0.html)
- [PowerShell 7.1 is no longer supported](shell.powershell.end-of-life-7.1.html)
- [PowerShell 7.2 (LTS) is no longer supported](shell.powershell.end-of-life-7.2.html)
- [PowerShell 7.3 is no longer supported](shell.powershell.end-of-life-7.3.html)
- [PowerShell 7.4 (LTS) is no longer supported](shell.powershell.end-of-life-7.4.html)
- [PowerShell 7.5 is no longer supported](shell.powershell.end-of-life-7.5.html)


## Data

This page is generated from [`registry/shell.json`](https://github.com/velella-sh/offing/blob/main/registry/shell.json), rule `shell.powershell.scheduled-eol-7.6`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/shell.powershell.scheduled-eol-7.6.html",
      "url": "https://velella.sh/offing/rules/shell.powershell.scheduled-eol-7.6.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/shell.powershell.scheduled-eol-7.6.html",
      "headline": "PowerShell 7.6 LTS reaches end of support on 2028-11-14 — dates, impact, migration",
      "description": "Microsoft's PowerShell support lifecycle states that PowerShell 7.6 LTS is supported until November 14, 2028.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "shell",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "PowerShell 7.6 LTS reaches end of support on 2028-11-14",
        "identifier": "pkg:github/powershell/powershell"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "PowerShell support lifecycle",
          "url": "https://learn.microsoft.com/powershell/scripting/install/powershell-support-lifecycle"
        },
        {
          "@type": "CreativeWork",
          "name": "PowerShell support lifecycle (MicrosoftDocs/PowerShell-Docs)",
          "url": "https://raw.githubusercontent.com/MicrosoftDocs/PowerShell-Docs/0c1f3090b1f33a1bfb99510ffbfa2b724f4911d8/reference/docs-conceptual/install/PowerShell-Support-Lifecycle.md"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/shell.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/shell.powershell.scheduled-eol-7.6.html#faq",
      "url": "https://velella.sh/offing/rules/shell.powershell.scheduled-eol-7.6.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/powershell/powershell?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2028-11-14. Affected versions: vers:semver/>=7.6.0|\u003c7.7.0-0. Source: PowerShell support lifecycle (https://learn.microsoft.com/powershell/scripting/install/powershell-support-lifecycle)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/powershell/powershell?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A newer supported PowerShell release when available"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/powershell/powershell?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/powershell/powershell."
          }
        }
      ]
    }
  ]
}
</script>
