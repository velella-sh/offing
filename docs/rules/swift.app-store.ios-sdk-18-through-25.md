---
title: "iOS 18 through 25 SDKs are not accepted for App Store uploads — dates, impact, migration"
description: "Starting April 28, 2026, apps uploaded to App Store Connect must be built with Xcode 26 or later using the iOS 26 SDK or later."
layout: doc
permalink: "/rules/swift.app-store.ios-sdk-18-through-25.html"
canonical_url: "https://velella.sh/offing/rules/swift.app-store.ios-sdk-18-through-25.html"
image: "/assets/og/swift.app-store.ios-sdk-18-through-25.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/swift.app-store.ios-sdk-18-through-25.json"
---

# iOS 18 through 25 SDKs are not accepted for App Store uploads

**End of support** as of 2026-04-28. Replacement: iOS 26 SDK or later. Source: [App Store Connect SDK minimum as of April 2026](https://developer.apple.com/news/?id=ueeok6yw).

Check a version:

```bash
offing check pkg:generic/ios-sdk
```

Starting April 28, 2026, apps uploaded to App Store Connect must be built with Xcode 26 or later using the iOS 26 SDK or later.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `swift` |
| Component | `pkg:generic/ios-sdk` |
| Affected versions | `vers:semver/>=18.0.0\|<26.0.0` |
| Date from the source | 2026-04-28 |
| Replacement | iOS 26 SDK or later |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `swift.app-store.ios-sdk-18-through-25` |

## Sources

- [App Store Connect SDK minimum as of April 2026](https://developer.apple.com/news/?id=ueeok6yw) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep CI Xcode selections and local SDKs on a toolchain that includes the required iOS SDK for App Store uploads.

**Steps**

1. **Build with a supported iOS SDK.** Update the Xcode and iOS SDK used for archive builds to iOS 26 SDK or later.

**Verification**

- `xcrun --sdk iphoneos --show-sdk-version`: Confirm the active iOS SDK meets the App Store Connect minimum.

## Detected by

The `swift` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [iOS 17 SDK is not accepted for App Store uploads](swift.app-store.ios-sdk-17.html)
- [iOS SDK older than 17 is not accepted for App Store uploads](swift.app-store.ios-sdk-below-17.html)

### Same ecosystem

- [iOS and iPadOS app targets below iOS 13 are not accepted for App Store uploads](swift.app-store.ios-below-13.html)
- [Xcode 15 through 25 are not accepted for App Store uploads](swift.xcode.app-store-15-through-25.html)
- [Xcode older than 15 is not accepted for App Store uploads](swift.xcode.app-store-below-15.html)


## Data

This page is generated from [`registry/swift.json`](https://github.com/velella-sh/offing/blob/main/registry/swift.json), rule `swift.app-store.ios-sdk-18-through-25`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/swift.app-store.ios-sdk-18-through-25.html",
      "url": "https://velella.sh/offing/rules/swift.app-store.ios-sdk-18-through-25.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/swift.app-store.ios-sdk-18-through-25.html",
      "headline": "iOS 18 through 25 SDKs are not accepted for App Store uploads — dates, impact, migration",
      "description": "Starting April 28, 2026, apps uploaded to App Store Connect must be built with Xcode 26 or later using the iOS 26 SDK or later.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "swift",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "iOS 18 through 25 SDKs are not accepted for App Store uploads",
        "identifier": "pkg:generic/ios-sdk"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "App Store Connect SDK minimum as of April 2026",
          "url": "https://developer.apple.com/news/?id=ueeok6yw"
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
      "@id": "https://velella.sh/offing/rules/swift.app-store.ios-sdk-18-through-25.html#faq",
      "url": "https://velella.sh/offing/rules/swift.app-store.ios-sdk-18-through-25.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/ios-sdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-04-28. Affected versions: vers:semver/>=18.0.0|\u003c26.0.0. Source: App Store Connect SDK minimum as of April 2026 (https://developer.apple.com/news/?id=ueeok6yw)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/ios-sdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "iOS 26 SDK or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/ios-sdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/ios-sdk."
          }
        }
      ]
    }
  ]
}
</script>
