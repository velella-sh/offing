---
title: "The FindwxWidgets wxWidgets_USE_FILE result variable is deprecated in CMake 4.2 — dates, impact, migration"
description: "CMake 4.2.0 deprecated the wxWidgets_USE_FILE result variable of the FindwxWidgets module on 2025-11-19. The FindwxWidgets module itself remains available."
layout: doc
permalink: "/rules/cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.html"
image: "/assets/og/cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.json"
---

# The FindwxWidgets wxWidgets_USE_FILE result variable is deprecated in CMake 4.2

**Deprecated** as of 2025-11-19. Replacement: Imported wxWidgets targets or target_link_libraries(). Source: [CMake 4.2 release notes](https://cmake.org/cmake/help/v4.2/release/4.2.html).

Check a version:

```bash
offing check pkg:generic/cmake-module/find-wxwidgets/wxWidgets_USE_FILE
```

CMake 4.2.0 deprecated the wxWidgets_USE_FILE result variable of the FindwxWidgets module on 2025-11-19. The FindwxWidgets module itself remains available.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `cpp` |
| Component | `pkg:generic/cmake-module/find-wxwidgets/wxWidgets_USE_FILE` |
| Affected versions | `vers:semver/>=4.2.0` |
| Date from the source | 2025-11-19 |
| Replacement | Imported wxWidgets targets or target_link_libraries() |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated` |

## Sources

- [CMake 4.2 release notes](https://cmake.org/cmake/help/v4.2/release/4.2.html) (accessed 2026-12-06)
- [CMake 4.2.0 release](https://github.com/Kitware/CMake/releases/tag/v4.2.0) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep find_package(wxWidgets) and remove include(${wxWidgets_USE_FILE}) usage.

**Steps**

1. **Remove wxWidgets_USE_FILE inclusion.** Link against wxWidgets targets or use wxWidgets_INCLUDE_DIRS and wxWidgets_DEFINITIONS directly instead of include(${wxWidgets_USE_FILE}).

**Verification**

- `cmake -S . -B build -Wdev`: Configure with developer warnings and confirm no FindwxWidgets deprecation warning is emitted.

## Detected by

The `cpp` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [The Visual Studio 12 2013 generator is removed](cpp.cmake.generator.visual-studio-12-2013.removed.html)
- [The Visual Studio 14 2015 generator is deprecated in CMake 4.2](cpp.cmake.generator.visual-studio-14-2015.deprecated.html)
- [The Visual Studio 14 2015 generator is removed in CMake 4.5](cpp.cmake.generator.visual-studio-14-2015.removed.html)
- [The CMakeFindFrameworks module is deprecated](cpp.cmake.module.cmake-find-frameworks.deprecated.html)
- [The FindGDAL module is deprecated](cpp.cmake.module.find-gdal.deprecated.html)
- [CMake policy versions older than 3.10 are deprecated](cpp.cmake.policy-below-3.10.deprecated.html)
- [CMake policy versions older than 3.5 are removed](cpp.cmake.policy-below-3.5.removed.html)


## Data

This page is generated from [`registry/cpp.json`](https://github.com/velella-sh/offing/blob/main/registry/cpp.json), rule `cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.html",
      "url": "https://velella.sh/offing/rules/cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.html",
      "headline": "The FindwxWidgets wxWidgets_USE_FILE result variable is deprecated in CMake 4.2 — dates, impact, migration",
      "description": "CMake 4.2.0 deprecated the wxWidgets_USE_FILE result variable of the FindwxWidgets module on 2025-11-19. The FindwxWidgets module itself remains available.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "cpp",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "The FindwxWidgets wxWidgets_USE_FILE result variable is deprecated in CMake 4.2",
        "identifier": "pkg:generic/cmake-module/find-wxwidgets/wxWidgets_USE_FILE"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "CMake 4.2 release notes",
          "url": "https://cmake.org/cmake/help/v4.2/release/4.2.html"
        },
        {
          "@type": "CreativeWork",
          "name": "CMake 4.2.0 release",
          "url": "https://github.com/Kitware/CMake/releases/tag/v4.2.0"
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
      "@id": "https://velella.sh/offing/rules/cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/cmake-module/find-wxwidgets/wxWidgets_USE_FILE?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2025-11-19. Affected versions: vers:semver/>=4.2.0. Source: CMake 4.2 release notes (https://cmake.org/cmake/help/v4.2/release/4.2.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/cmake-module/find-wxwidgets/wxWidgets_USE_FILE?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Imported wxWidgets targets or target_link_libraries()"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/cmake-module/find-wxwidgets/wxWidgets_USE_FILE?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/cmake-module/find-wxwidgets/wxWidgets_USE_FILE."
          }
        }
      ]
    }
  ]
}
</script>
