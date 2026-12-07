---
title: "The CMakeFindFrameworks module is deprecated — dates, impact, migration"
description: "CMake 3.31 deprecated the CMakeFindFrameworks module via policy CMP0173. Projects should use find_library() instead. CMake 3.31.0 was published on 2024-11-06."
layout: doc
permalink: "/rules/cpp.cmake.module.cmake-find-frameworks.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/cpp.cmake.module.cmake-find-frameworks.deprecated.html"
image: "/assets/og/cpp.cmake.module.cmake-find-frameworks.deprecated.svg"
review_date: "2026-12-07"
last_modified_at: "2026-12-07"
json_twin: "/rules/cpp.cmake.module.cmake-find-frameworks.deprecated.json"
---

# The CMakeFindFrameworks module is deprecated

**Deprecated** as of 2024-11-06. Replacement: find_library(). Source: [CMake 3.31 release notes (CMakeFindFrameworks deprecated)](https://cmake.org/cmake/help/latest/release/3.31.html).

Check a version:

```bash
offing check pkg:generic/cmake-module/cmake-find-frameworks
```

CMake 3.31 deprecated the CMakeFindFrameworks module via policy CMP0173. Projects should use find_library() instead. CMake 3.31.0 was published on 2024-11-06.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `cpp` |
| Component | `pkg:generic/cmake-module/cmake-find-frameworks` |
| Affected versions | `vers:semver/*` |
| Date from the source | 2024-11-06 |
| Replacement | find_library() |
| Evidence last seen | 2026-10-19 |
| Reviewed | 2026-12-07 by antigravity-agent |
| Review due | 2027-06-05 (180 days after the last review) |
| Rule ID | `cpp.cmake.module.cmake-find-frameworks.deprecated` |

## Sources

- [CMake 3.31 release notes (CMakeFindFrameworks deprecated)](https://cmake.org/cmake/help/latest/release/3.31.html) (accessed 2026-12-06)
- [CMakeFindFrameworks module documentation](https://cmake.org/cmake/help/latest/module/CMakeFindFrameworks.html) (accessed 2026-12-06)
- [CMake 3.31.0 release](https://github.com/Kitware/CMake/releases/tag/v3.31.0) (accessed 2026-12-07)

## Migration

**Constraints**

- Preserve the framework search paths and the library names the project already expects when rewriting calls to find_library().

**Steps**

1. **Replace CMakeFindFrameworks with find_library.** Remove include(CMakeFindFrameworks) / cmake_find_frameworks() and locate the same frameworks with find_library().

**Verification**

- `cmake -S . -B build -Wdev`: Configure with developer warnings and confirm the CMP0173 deprecation is gone.

## Detected by

The `cpp` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [The Visual Studio 12 2013 generator is removed](cpp.cmake.generator.visual-studio-12-2013.removed.html)
- [The Visual Studio 14 2015 generator is deprecated in CMake 4.2](cpp.cmake.generator.visual-studio-14-2015.deprecated.html)
- [The Visual Studio 14 2015 generator is removed in CMake 4.5](cpp.cmake.generator.visual-studio-14-2015.removed.html)
- [The FindGDAL module is deprecated](cpp.cmake.module.find-gdal.deprecated.html)
- [The FindwxWidgets wxWidgets_USE_FILE result variable is deprecated in CMake 4.2](cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.html)
- [CMake policy versions older than 3.10 are deprecated](cpp.cmake.policy-below-3.10.deprecated.html)
- [CMake policy versions older than 3.5 are removed](cpp.cmake.policy-below-3.5.removed.html)


## Data

This page is generated from [`registry/cpp.json`](https://github.com/velella-sh/offing/blob/main/registry/cpp.json), rule `cpp.cmake.module.cmake-find-frameworks.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/cpp.cmake.module.cmake-find-frameworks.deprecated.html",
      "url": "https://velella.sh/offing/rules/cpp.cmake.module.cmake-find-frameworks.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/cpp.cmake.module.cmake-find-frameworks.deprecated.html",
      "headline": "The CMakeFindFrameworks module is deprecated — dates, impact, migration",
      "description": "CMake 3.31 deprecated the CMakeFindFrameworks module via policy CMP0173. Projects should use find_library() instead. CMake 3.31.0 was published on 2024-11-06.",
      "inLanguage": "en",
      "dateModified": "2026-12-07",
      "keywords": [
        "deprecated",
        "cpp",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "The CMakeFindFrameworks module is deprecated",
        "identifier": "pkg:generic/cmake-module/cmake-find-frameworks"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "CMake 3.31 release notes (CMakeFindFrameworks deprecated)",
          "url": "https://cmake.org/cmake/help/latest/release/3.31.html"
        },
        {
          "@type": "CreativeWork",
          "name": "CMakeFindFrameworks module documentation",
          "url": "https://cmake.org/cmake/help/latest/module/CMakeFindFrameworks.html"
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
      "@id": "https://velella.sh/offing/rules/cpp.cmake.module.cmake-find-frameworks.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/cpp.cmake.module.cmake-find-frameworks.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/cmake-module/cmake-find-frameworks?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2024-11-06. Affected versions: vers:semver/*. Source: CMake 3.31 release notes (CMakeFindFrameworks deprecated) (https://cmake.org/cmake/help/latest/release/3.31.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/cmake-module/cmake-find-frameworks?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "find_library()"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/cmake-module/cmake-find-frameworks?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/cmake-module/cmake-find-frameworks."
          }
        }
      ]
    }
  ]
}
</script>
