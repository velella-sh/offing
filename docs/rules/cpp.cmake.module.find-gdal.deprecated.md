---
title: "The FindGDAL module is deprecated — dates, impact, migration"
description: "CMake 4.0 deprecated the FindGDAL module in favor of upstream GDAL's official CMake package configuration file. Projects should call find_package(GDAL CONFIG) instead."
layout: doc
permalink: "/rules/cpp.cmake.module.find-gdal.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/cpp.cmake.module.find-gdal.deprecated.html"
image: "/assets/og/cpp.cmake.module.find-gdal.deprecated.svg"
review_date: "2026-12-07"
last_modified_at: "2026-12-07"
json_twin: "/rules/cpp.cmake.module.find-gdal.deprecated.json"
---

# The FindGDAL module is deprecated

**Deprecated** as of 2025-03-27. Replacement: find_package(GDAL CONFIG) using GDAL's upstream CMake package. Source: [CMake 4.0 release notes (FindGDAL deprecated)](https://cmake.org/cmake/help/latest/release/4.0.html).

Check a version:

```bash
offing check pkg:generic/cmake-module/find-gdal
```

CMake 4.0 deprecated the FindGDAL module in favor of upstream GDAL's official CMake package configuration file. Projects should call find_package(GDAL CONFIG) instead. CMake 4.0.0 was published on 2025-03-27.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `cpp` |
| Component | `pkg:generic/cmake-module/find-gdal` |
| Affected versions | `vers:semver/*` |
| Date from the source | 2025-03-27 |
| Replacement | find_package(GDAL CONFIG) using GDAL's upstream CMake package |
| Evidence last seen | 2026-10-19 |
| Reviewed | 2026-12-07 by antigravity-agent |
| Review due | 2027-06-05 (180 days after the last review) |
| Rule ID | `cpp.cmake.module.find-gdal.deprecated` |

## Sources

- [CMake 4.0 release notes (FindGDAL deprecated)](https://cmake.org/cmake/help/latest/release/4.0.html) (accessed 2026-12-06)
- [FindGDAL module documentation](https://cmake.org/cmake/help/latest/module/FindGDAL.html) (accessed 2026-12-06)
- [CMake 4.0.0 release](https://github.com/Kitware/CMake/releases/tag/v4.0.0) (accessed 2026-12-07)

## Migration

**Constraints**

- Confirm the GDAL install that the project uses ships a CONFIG package before dropping FindGDAL.
- Target and variable names may differ between FindGDAL and the upstream CONFIG package; update link lines to match.

**Steps**

1. **Switch to find_package(GDAL CONFIG).** Replace find_package(GDAL) / include(FindGDAL) with find_package(GDAL CONFIG) and link the imported targets the upstream package exports.

**Verification**

- `cmake -S . -B build && cmake --build build`: Configure and build after the GDAL find_package change.

## Detected by

The `cpp` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [The Visual Studio 12 2013 generator is removed](cpp.cmake.generator.visual-studio-12-2013.removed.html)
- [The Visual Studio 14 2015 generator is deprecated in CMake 4.2](cpp.cmake.generator.visual-studio-14-2015.deprecated.html)
- [The Visual Studio 14 2015 generator is removed in CMake 4.5](cpp.cmake.generator.visual-studio-14-2015.removed.html)
- [The CMakeFindFrameworks module is deprecated](cpp.cmake.module.cmake-find-frameworks.deprecated.html)
- [The FindwxWidgets wxWidgets_USE_FILE result variable is deprecated in CMake 4.2](cpp.cmake.module.find-wxwidgets.wxwidgets-use-file.deprecated.html)
- [CMake policy versions older than 3.10 are deprecated](cpp.cmake.policy-below-3.10.deprecated.html)
- [CMake policy versions older than 3.5 are removed](cpp.cmake.policy-below-3.5.removed.html)


## Data

This page is generated from [`registry/cpp.json`](https://github.com/velella-sh/offing/blob/main/registry/cpp.json), rule `cpp.cmake.module.find-gdal.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/cpp.cmake.module.find-gdal.deprecated.html",
      "url": "https://velella.sh/offing/rules/cpp.cmake.module.find-gdal.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/cpp.cmake.module.find-gdal.deprecated.html",
      "headline": "The FindGDAL module is deprecated — dates, impact, migration",
      "description": "CMake 4.0 deprecated the FindGDAL module in favor of upstream GDAL's official CMake package configuration file. Projects should call find_package(GDAL CONFIG) instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-07",
      "keywords": [
        "deprecated",
        "cpp",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "The FindGDAL module is deprecated",
        "identifier": "pkg:generic/cmake-module/find-gdal"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "CMake 4.0 release notes (FindGDAL deprecated)",
          "url": "https://cmake.org/cmake/help/latest/release/4.0.html"
        },
        {
          "@type": "CreativeWork",
          "name": "FindGDAL module documentation",
          "url": "https://cmake.org/cmake/help/latest/module/FindGDAL.html"
        },
        {
          "@type": "CreativeWork",
          "name": "CMake 4.0.0 release",
          "url": "https://github.com/Kitware/CMake/releases/tag/v4.0.0"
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
      "@id": "https://velella.sh/offing/rules/cpp.cmake.module.find-gdal.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/cpp.cmake.module.find-gdal.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/cmake-module/find-gdal?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2025-03-27. Affected versions: vers:semver/*. Source: CMake 4.0 release notes (FindGDAL deprecated) (https://cmake.org/cmake/help/latest/release/4.0.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/cmake-module/find-gdal?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "find_package(GDAL CONFIG) using GDAL's upstream CMake package"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/cmake-module/find-gdal?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/cmake-module/find-gdal."
          }
        }
      ]
    }
  ]
}
</script>
