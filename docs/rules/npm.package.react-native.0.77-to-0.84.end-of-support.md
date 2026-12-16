---
title: "React Native 0.77 through 0.84 are unsupported — dates, impact, migration"
description: "The React Native release schedule lists the 0.77.x through 0.84.x minor series as Unsupported."
layout: doc
permalink: "/rules/npm.package.react-native.0.77-to-0.84.end-of-support.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.react-native.0.77-to-0.84.end-of-support.html"
image: "/assets/og/npm.package.react-native.0.77-to-0.84.end-of-support.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/npm.package.react-native.0.77-to-0.84.end-of-support.json"
---

# React Native 0.77 through 0.84 are unsupported

**End of support** as of 2026-08-11. Replacement: React Native 0.87 (Active). Source: [React Native Releases Working Group support policy](https://github.com/reactwg/react-native-releases/blob/main/docs/support.md).

Check a version:

```bash
offing check pkg:npm/react-native
```

The React Native release schedule lists the 0.77.x through 0.84.x minor series as Unsupported. No new releases are expected, except possible fixes for very important regressions, and the Release Crew recommends upgrading as soon as possible.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/react-native` |
| Affected versions | `vers:npm/>=0.77.0-0\|<0.85.0-0` |
| Date from the source | 2026-08-11 |
| Replacement | React Native 0.87 (Active) |
| Evidence last seen | 2026-10-23 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `npm.package.react-native.0.77-to-0.84.end-of-support` |

## Sources

- [React Native Releases Working Group support policy](https://github.com/reactwg/react-native-releases/blob/main/docs/support.md) (accessed 2026-12-05)
- [React Native releases overview](https://reactnative.dev/releases/overview) (accessed 2026-12-05)
- [React Native upgrading guide](https://reactnative.dev/docs/upgrading) (accessed 2026-12-05)
- [React Native Upgrade Helper](https://react-native-community.github.io/upgrade-helper/) (accessed 2026-12-05)
- [React Native 0.87 release announces end of support for 0.84](https://reactnative.dev/blog/2026/08/11/react-native-0.87) (accessed 2026-12-05)

## Migration

**Constraints**

- Preserve the application's JavaScript behavior and its Android and iOS native customizations while applying the official template changes.
- Upgrade incrementally and review the Upgrade Helper diff and release notes for every intervening React Native minor series.
- For Expo projects, upgrade Expo SDK versions one at a time and use the React Native version supported by each SDK.

**Steps**

1. **Choose the React Native or Expo upgrade path.** For a React Native Community CLI application, plan an incremental path to an Active release. For an Expo application, follow Expo's SDK upgrade walkthrough one SDK at a time instead of setting react-native independently.
2. **Update React Native and its peer dependencies.** For each step, use the package.json diff in Upgrade Helper to update react-native, react, and the related @react-native packages to the versions required by that release.
3. **Apply the native project template changes.** Use Upgrade Helper for each intervening minor series and manually apply its Android, iOS, Metro, Babel, CocoaPods, and Gradle template changes while preserving project-specific native code.
4. **Review changed React Native APIs.** Check each reported react-native import against the intervening release notes and replace APIs that were removed, renamed, or changed before moving to the next release.

**Verification**

- `npm ls react-native react`: Confirm that React Native and React resolve to the versions required by the target release.
- `npm run lint --if-present`: Check JavaScript and TypeScript code after applying API changes.
- `npm test --if-present`: Run the repository tests after each incremental upgrade.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [react-native majors 1000 are deprecated](npm.package.react-native.major-1000.deprecated.html)

### Same ecosystem

- [abab is deprecated](npm.package.abab.deprecated.html)
- [@alwaysmeticulous/cli majors 1 are deprecated](npm.package.alwaysmeticulous.cli.major-1.deprecated.html)
- [@alwaysmeticulous/common majors 1 are deprecated](npm.package.alwaysmeticulous.common.major-1.deprecated.html)
- [@angular/core v18 and older are no longer supported](npm.package.angular.core.v18-and-older.end-of-support.html)
- [@angular/core v19 is no longer supported](npm.package.angular.core.v19.end-of-support.html)
- [Angular 20 long-term support ended on 2026-11-28](npm.package.angular.core.v20.scheduled-end-of-life.html)
- [@angular/core v21 reaches end of life on 2027-06-30](npm.package.angular.core.v21.scheduled-end-of-life.html)
- [@angular/core v22 reaches end of life on 2028-06-30](npm.package.angular.core.v22.scheduled-end-of-life.html)


## Data

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.react-native.0.77-to-0.84.end-of-support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.react-native.0.77-to-0.84.end-of-support.html",
      "url": "https://velella.sh/offing/rules/npm.package.react-native.0.77-to-0.84.end-of-support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.react-native.0.77-to-0.84.end-of-support.html",
      "headline": "React Native 0.77 through 0.84 are unsupported — dates, impact, migration",
      "description": "The React Native release schedule lists the 0.77.x through 0.84.x minor series as Unsupported.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-support",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "React Native 0.77 through 0.84 are unsupported",
        "identifier": "pkg:npm/react-native"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "React Native Releases Working Group support policy",
          "url": "https://github.com/reactwg/react-native-releases/blob/main/docs/support.md"
        },
        {
          "@type": "CreativeWork",
          "name": "React Native releases overview",
          "url": "https://reactnative.dev/releases/overview"
        },
        {
          "@type": "CreativeWork",
          "name": "React Native upgrading guide",
          "url": "https://reactnative.dev/docs/upgrading"
        },
        {
          "@type": "CreativeWork",
          "name": "React Native Upgrade Helper",
          "url": "https://react-native-community.github.io/upgrade-helper/"
        },
        {
          "@type": "CreativeWork",
          "name": "React Native 0.87 release announces end of support for 0.84",
          "url": "https://reactnative.dev/blog/2026/08/11/react-native-0.87"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/npm.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/npm.package.react-native.0.77-to-0.84.end-of-support.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.react-native.0.77-to-0.84.end-of-support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/react-native?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-08-11. Affected versions: vers:npm/>=0.77.0-0|\u003c0.85.0-0. Source: React Native Releases Working Group support policy (https://github.com/reactwg/react-native-releases/blob/main/docs/support.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/react-native?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "React Native 0.87 (Active)"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/react-native?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/react-native."
          }
        }
      ]
    }
  ]
}
</script>
