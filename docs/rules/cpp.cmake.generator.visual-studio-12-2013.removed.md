---
title: "The Visual Studio 12 2013 generator is removed — dates, impact, migration"
description: "CMake 3.31 removed the Visual Studio 12 2013 generator. Projects and presets that still name that generator cannot configure on CMake 3.31 or newer. CMake 3.31.0 was published on 2024-11-06."
layout: doc
permalink: "/rules/cpp.cmake.generator.visual-studio-12-2013.removed.html"
canonical_url: "https://velella.sh/offing/rules/cpp.cmake.generator.visual-studio-12-2013.removed.html"
image: "/assets/og/cpp.cmake.generator.visual-studio-12-2013.removed.svg"
review_date: "2026-12-07"
last_modified_at: "2026-12-07"
json_twin: "/rules/cpp.cmake.generator.visual-studio-12-2013.removed.json"
---

# The Visual Studio 12 2013 generator is removed

**Removed** as of 2024-11-06. Replacement: A still-supported Visual Studio generator, such as Visual Studio 17 2022. Source: [CMake 3.31 release notes (Visual Studio 12 2013 generator removed)](https://cmake.org/cmake/help/latest/release/3.31.html).

Check a version:

```bash
offing check pkg:generic/cmake-generator/visual-studio-12-2013
```

CMake 3.31 removed the Visual Studio 12 2013 generator. Projects and presets that still name that generator cannot configure on CMake 3.31 or newer. CMake 3.31.0 was published on 2024-11-06.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `cpp` |
| Component | `pkg:generic/cmake-generator/visual-studio-12-2013` |
| Affected versions | `vers:semver/*` |
| Date from the source | 2024-11-06 |
| Replacement | A still-supported Visual Studio generator, such as Visual Studio 17 2022 |
| Evidence last seen | 2026-10-19 |
| Reviewed | 2026-12-07 by antigravity-agent |
| Review due | 2027-06-05 (180 days after the last review) |
| Rule ID | `cpp.cmake.generator.visual-studio-12-2013.removed` |

## Sources

- [CMake 3.31 release notes (Visual Studio 12 2013 generator removed)](https://cmake.org/cmake/help/latest/release/3.31.html) (accessed 2026-12-06)
- [Visual Studio 12 2013 generator documentation](https://cmake.org/cmake/help/latest/generator/Visual%20Studio%2012%202013.html) (accessed 2026-10-19)
- [CMake Visual Studio 12 2013 generator (removed)](https://cmake.org/cmake/help/latest/generator/Visual%20Studio%2012%202013.html) (accessed 2026-12-06)
- [CMake 3.31.0 release](https://github.com/Kitware/CMake/releases/tag/v3.31.0) (accessed 2026-12-07)

## Migration

**Constraints**

- Update CMake presets, CI matrix generator names, and documented configure commands together so every surface names the same supported generator.

**Steps**

1. **Replace the Visual Studio 12 2013 generator.** Change every reported generator name from Visual Studio 12 2013 to a supported Visual Studio generator installed on the build hosts.

**Verification**

- `cmake -G "Visual Studio 17 2022" -S . -B build`: Configure with a supported Visual Studio generator.

## Detected by

The `cpp` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [The Visual Studio 14 2015 generator is deprecated in CMake 4.2](cpp.cmake.generator.visual-studio-14-2015.deprecated.html)
- [The Visual Studio 14 2015 generator is removed in CMake 4.5](cpp.cmake.generator.visual-studio-14-2015.removed.html)
- [The CMakeFindFrameworks module is deprecated](cpp.cmake.module.cmake-find-frameworks.deprecated.html)
- [The FindGDAL module is deprecated](cpp.cmake.module.find-gdal.deprecated.html)
- [The FindwxWidgets wxWidgets_USE_FILE result variable is deprecated in CMake 4.2](cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.html)
- [CMake policy versions older than 3.10 are deprecated](cpp.cmake.policy-below-3.10.deprecated.html)
- [CMake policy versions older than 3.5 are removed](cpp.cmake.policy-below-3.5.removed.html)


## Data

This page is generated from [`registry/cpp.json`](https://github.com/velella-sh/offing/blob/main/registry/cpp.json), rule `cpp.cmake.generator.visual-studio-12-2013.removed`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/cpp.cmake.generator.visual-studio-12-2013.removed.html",
      "url": "https://velella.sh/offing/rules/cpp.cmake.generator.visual-studio-12-2013.removed.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/cpp.cmake.generator.visual-studio-12-2013.removed.html",
      "headline": "The Visual Studio 12 2013 generator is removed — dates, impact, migration",
      "description": "CMake 3.31 removed the Visual Studio 12 2013 generator. Projects and presets that still name that generator cannot configure on CMake 3.31 or newer. CMake 3.31.0 was published on 2024-11-06.",
      "inLanguage": "en",
      "dateModified": "2026-12-07",
      "keywords": [
        "removed",
        "cpp",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "The Visual Studio 12 2013 generator is removed",
        "identifier": "pkg:generic/cmake-generator/visual-studio-12-2013"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "CMake 3.31 release notes (Visual Studio 12 2013 generator removed)",
          "url": "https://cmake.org/cmake/help/latest/release/3.31.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Visual Studio 12 2013 generator documentation",
          "url": "https://cmake.org/cmake/help/latest/generator/Visual%20Studio%2012%202013.html"
        },
        {
          "@type": "CreativeWork",
          "name": "CMake Visual Studio 12 2013 generator (removed)",
          "url": "https://cmake.org/cmake/help/latest/generator/Visual%20Studio%2012%202013.html"
        },
        {
          "@type": "CreativeWork",
          "name": "CMake 3.31.0 release",
          "url": "https://github.com/Kitware/CMake/releases/tag/v3.31.0"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/cpp.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/cpp.cmake.generator.visual-studio-12-2013.removed.html#faq",
      "url": "https://velella.sh/offing/rules/cpp.cmake.generator.visual-studio-12-2013.removed.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/cmake-generator/visual-studio-12-2013?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2024-11-06. Affected versions: vers:semver/*. Source: CMake 3.31 release notes (Visual Studio 12 2013 generator removed) (https://cmake.org/cmake/help/latest/release/3.31.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/cmake-generator/visual-studio-12-2013?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A still-supported Visual Studio generator, such as Visual Studio 17 2022"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/cmake-generator/visual-studio-12-2013?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/cmake-generator/visual-studio-12-2013."
          }
        }
      ]
    }
  ]
}
</script>
