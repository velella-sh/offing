---
title: "Xcode 15 through 25 are not accepted for App Store uploads — dates, impact, migration"
description: "App Store Connect required Xcode 16 or later from April 24, 2025 and requires Xcode 26 or later with the applicable platform SDK from April 28, 2026."
layout: doc
permalink: "/rules/swift.xcode.app-store-15-through-25.html"
canonical_url: "https://velella.sh/offing/rules/swift.xcode.app-store-15-through-25.html"
image: "/assets/og/swift.xcode.app-store-15-through-25.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/swift.xcode.app-store-15-through-25.json"
---

# Xcode 15 through 25 are not accepted for App Store uploads

**End of support** as of 2026-04-28. Replacement: Xcode 26 or later. Source: [SDK minimum requirements — App Store upcoming requirements (Xcode 26)](https://developer.apple.com/news/upcoming-requirements/?id=04282026a).

Check a version:

```bash
offing check pkg:generic/xcode
```

App Store Connect required Xcode 16 or later from April 24, 2025 and requires Xcode 26 or later with the applicable platform SDK from April 28, 2026.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `swift` |
| Component | `pkg:generic/xcode` |
| Affected versions | `vers:semver/>=15.0.0\|<26.0.0` |
| Date from the source | 2026-04-28 |
| Replacement | Xcode 26 or later |
| Evidence last seen | 2026-10-19 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `swift.xcode.app-store-15-through-25` |

## Sources

- [SDK minimum requirements — App Store upcoming requirements (Xcode 26)](https://developer.apple.com/news/upcoming-requirements/?id=04282026a) (accessed 2026-12-05)
- [Get ready with the latest beta releases — Xcode 16 App Store submission requirement](https://developer.apple.com/news/?id=9s0rgdy9) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep .xcode-version, CI Xcode selections, and local installs on one Xcode release that App Store Connect still accepts.

**Steps**

1. **Raise the Xcode pin.** Change the reported .xcode-version (or equivalent CI Xcode version) from the 15–25 line to Xcode 26 or later.
2. **Align other Xcode surfaces.** Update CI macOS/Xcode images and documented install steps so they match the new pin.

**Verification**

- `xcodebuild -version`: Confirm the active Xcode is the intended release.
- `xcodebuild -scheme "$(basename "$PWD")" -destination 'generic/platform=iOS' build`: Build with the new Xcode before uploading to App Store Connect.
- `swift build && swift test`: Build and test the Swift package on the toolchain that matches the new Xcode.

## Detected by

The `swift` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Xcode older than 15 is not accepted for App Store uploads](swift.xcode.app-store-below-15.html)

### Same ecosystem

- [iOS and iPadOS app targets below iOS 13 are not accepted for App Store uploads](swift.app-store.ios-below-13.html)
- [iOS 17 SDK is not accepted for App Store uploads](swift.app-store.ios-sdk-17.html)
- [iOS 18 through 25 SDKs are not accepted for App Store uploads](swift.app-store.ios-sdk-18-through-25.html)
- [iOS SDK older than 17 is not accepted for App Store uploads](swift.app-store.ios-sdk-below-17.html)


## Data

This page is generated from [`registry/swift.json`](https://github.com/velella-sh/offing/blob/main/registry/swift.json), rule `swift.xcode.app-store-15-through-25`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/swift.xcode.app-store-15-through-25.html",
      "url": "https://velella.sh/offing/rules/swift.xcode.app-store-15-through-25.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/swift.xcode.app-store-15-through-25.html",
      "headline": "Xcode 15 through 25 are not accepted for App Store uploads — dates, impact, migration",
      "description": "App Store Connect required Xcode 16 or later from April 24, 2025 and requires Xcode 26 or later with the applicable platform SDK from April 28, 2026.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-support",
        "swift",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Xcode 15 through 25 are not accepted for App Store uploads",
        "identifier": "pkg:generic/xcode"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "SDK minimum requirements — App Store upcoming requirements (Xcode 26)",
          "url": "https://developer.apple.com/news/upcoming-requirements/?id=04282026a"
        },
        {
          "@type": "CreativeWork",
          "name": "Get ready with the latest beta releases — Xcode 16 App Store submission requirement",
          "url": "https://developer.apple.com/news/?id=9s0rgdy9"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/swift.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/swift.xcode.app-store-15-through-25.html#faq",
      "url": "https://velella.sh/offing/rules/swift.xcode.app-store-15-through-25.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/xcode?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-04-28. Affected versions: vers:semver/>=15.0.0|\u003c26.0.0. Source: SDK minimum requirements — App Store upcoming requirements (Xcode 26) (https://developer.apple.com/news/upcoming-requirements/?id=04282026a)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/xcode?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Xcode 26 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/xcode?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/xcode."
          }
        }
      ]
    }
  ]
}
</script>
