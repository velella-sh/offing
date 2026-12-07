---
title: "The Visual Studio 14 2015 generator is removed in CMake 4.5 — dates, impact, migration"
description: "CMake 4.5.0 removed the Visual Studio 14 2015 generator on 2026-11-12. Projects and presets that still name that generator cannot configure on CMake 4.5 or newer."
layout: doc
permalink: "/rules/cpp.cmake.generator.visual-studio-14-2015.removed.html"
canonical_url: "https://velella.sh/offing/rules/cpp.cmake.generator.visual-studio-14-2015.removed.html"
image: "/assets/og/cpp.cmake.generator.visual-studio-14-2015.removed.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/cpp.cmake.generator.visual-studio-14-2015.removed.json"
---

# The Visual Studio 14 2015 generator is removed in CMake 4.5

**Removed** as of 2026-11-12. Replacement: Visual Studio 17 2022 or NMake Makefiles. Source: [CMake 4.5 release notes](https://raw.githubusercontent.com/Kitware/CMake/f3a3cb0c6542ee497d8e9ec85f3603acb64736ca/Help/release/4.5.rst).

Check a version:

```bash
offing check pkg:generic/cmake-generator/visual-studio-14-2015
```

CMake 4.5.0 removed the Visual Studio 14 2015 generator on 2026-11-12. Projects and presets that still name that generator cannot configure on CMake 4.5 or newer.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `cpp` |
| Component | `pkg:generic/cmake-generator/visual-studio-14-2015` |
| Affected versions | `vers:semver/>=4.5.0` |
| Date from the source | 2026-11-12 |
| Replacement | Visual Studio 17 2022 or NMake Makefiles |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `cpp.cmake.generator.visual-studio-14-2015.removed` |

## Sources

- [CMake 4.5 release notes](https://raw.githubusercontent.com/Kitware/CMake/f3a3cb0c6542ee497d8e9ec85f3603acb64736ca/Help/release/4.5.rst) (accessed 2026-12-06)
- [CMake 4.5.0 release](https://github.com/Kitware/CMake/releases/tag/v4.5.0) (accessed 2026-12-06)

## Migration

**Constraints**

- Update CMake presets, CI matrix generator names, and documented configure commands together.

**Steps**

1. **Replace the Visual Studio 14 2015 generator.** Change the generator name from Visual Studio 14 2015 to a supported Visual Studio generator.

**Verification**

- `cmake -G "Visual Studio 17 2022" -S . -B build`: Configure with a supported Visual Studio generator.

## Detected by

The `cpp` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [The Visual Studio 14 2015 generator is deprecated in CMake 4.2](cpp.cmake.generator.visual-studio-14-2015.deprecated.html)

### Same ecosystem

- [The Visual Studio 12 2013 generator is removed](cpp.cmake.generator.visual-studio-12-2013.removed.html)
- [The CMakeFindFrameworks module is deprecated](cpp.cmake.module.cmake-find-frameworks.deprecated.html)
- [The FindGDAL module is deprecated](cpp.cmake.module.find-gdal.deprecated.html)
- [The FindwxWidgets wxWidgets_USE_FILE result variable is deprecated in CMake 4.2](cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.html)
- [CMake policy versions older than 3.10 are deprecated](cpp.cmake.policy-below-3.10.deprecated.html)
- [CMake policy versions older than 3.5 are removed](cpp.cmake.policy-below-3.5.removed.html)


## Data

This page is generated from [`registry/cpp.json`](https://github.com/velella-sh/offing/blob/main/registry/cpp.json), rule `cpp.cmake.generator.visual-studio-14-2015.removed`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/cpp.cmake.generator.visual-studio-14-2015.removed.html",
      "url": "https://velella.sh/offing/rules/cpp.cmake.generator.visual-studio-14-2015.removed.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/cpp.cmake.generator.visual-studio-14-2015.removed.html",
      "headline": "The Visual Studio 14 2015 generator is removed in CMake 4.5 — dates, impact, migration",
      "description": "CMake 4.5.0 removed the Visual Studio 14 2015 generator on 2026-11-12. Projects and presets that still name that generator cannot configure on CMake 4.5 or newer.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "cpp",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "The Visual Studio 14 2015 generator is removed in CMake 4.5",
        "identifier": "pkg:generic/cmake-generator/visual-studio-14-2015"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "CMake 4.5 release notes",
          "url": "https://raw.githubusercontent.com/Kitware/CMake/f3a3cb0c6542ee497d8e9ec85f3603acb64736ca/Help/release/4.5.rst"
        },
        {
          "@type": "CreativeWork",
          "name": "CMake 4.5.0 release",
          "url": "https://github.com/Kitware/CMake/releases/tag/v4.5.0"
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
      "@id": "https://velella.sh/offing/rules/cpp.cmake.generator.visual-studio-14-2015.removed.html#faq",
      "url": "https://velella.sh/offing/rules/cpp.cmake.generator.visual-studio-14-2015.removed.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/cmake-generator/visual-studio-14-2015?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2026-11-12. Affected versions: vers:semver/>=4.5.0. Source: CMake 4.5 release notes (https://raw.githubusercontent.com/Kitware/CMake/f3a3cb0c6542ee497d8e9ec85f3603acb64736ca/Help/release/4.5.rst)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/cmake-generator/visual-studio-14-2015?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Visual Studio 17 2022 or NMake Makefiles"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/cmake-generator/visual-studio-14-2015?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/cmake-generator/visual-studio-14-2015."
          }
        }
      ]
    }
  ]
}
</script>
