---
title: "Google Play requires targetSdk 36+ for new phone and tablet apps and updates — dates, impact, migration"
description: "Starting August 31, 2026, new apps and app updates must target Android 16 (API level 36) or higher to be submitted to Google Play (default phone and tablet apps; Wear OS, Automotive, TV, and XR have…"
layout: doc
permalink: "/rules/android.target-sdk.new-apps.default-below-36.html"
canonical_url: "https://velella.sh/offing/rules/android.target-sdk.new-apps.default-below-36.html"
image: "/assets/og/android.target-sdk.new-apps.default-below-36.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/android.target-sdk.new-apps.default-below-36.json"
---

# Google Play requires targetSdk 36+ for new phone and tablet apps and updates

**End of support** as of 2026-08-31. Replacement: targetSdk 36 or higher (new apps and app updates; default phone and tablet apps). Source: [Meet Google Play's target API level requirement](https://developer.android.com/google/play/requirements/target-sdk).

Check a version:

```bash
offing check pkg:generic/android/targetSdk
```

Starting August 31, 2026, new apps and app updates must target Android 16 (API level 36) or higher to be submitted to Google Play (default phone and tablet apps; Wear OS, Automotive, TV, and XR have separate thresholds).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `android` |
| Component | `pkg:generic/android/targetSdk` |
| Affected versions | `vers:intdot/<36` |
| Date from the source | 2026-08-31 |
| Replacement | targetSdk 36 or higher (new apps and app updates; default phone and tablet apps) |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `android.target-sdk.new-apps.default-below-36` |

## Sources

- [Meet Google Play's target API level requirement](https://developer.android.com/google/play/requirements/target-sdk) (accessed 2026-12-06)

## Migration

**Constraints**

- Raising targetSdk can change platform behavior; read the Android 16 behavior-changes documentation before shipping.

**Steps**

1. **Raise targetSdk to 36 or higher.** Change the reported targetSdk in build.gradle(.kts) (or the version-catalog key or variable that supplies it) to 36 or higher.
2. **Align other targetSdk declarations.** Update every other module defaultConfig, product flavor, and version-catalog key that still pins a targetSdk below 36.

**Verification**

- `./gradlew assembleDebug`: Build a debug APK with the raised targetSdk.

## Detected by

The `android` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Google Play requires targetSdk 35+ for existing phone and tablet apps](android.target-sdk.existing.default-below-35.html)

### Same ecosystem

- [Google Play Billing Library 5 is past its deprecation deadline](android.play-billing.version-5.html)
- [Google Play Billing Library 6 is past its deprecation deadline](android.play-billing.version-6.html)
- [Google Play Billing Library 7 is past its deprecation deadline](android.play-billing.version-7.html)
- [Google Play Billing Library 8 reaches its new-app and update deadline on 2027-08-31](android.play-billing.version-8.html)
- [Google Play Billing Library 9 reaches its new-app and update deadline on 2028-08-31](android.play-billing.version-9.html)


## Data

This page is generated from [`registry/android.json`](https://github.com/velella-sh/offing/blob/main/registry/android.json), rule `android.target-sdk.new-apps.default-below-36`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/android.target-sdk.new-apps.default-below-36.html",
      "url": "https://velella.sh/offing/rules/android.target-sdk.new-apps.default-below-36.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/android.target-sdk.new-apps.default-below-36.html",
      "headline": "Google Play requires targetSdk 36+ for new phone and tablet apps and updates — dates, impact, migration",
      "description": "Starting August 31, 2026, new apps and app updates must target Android 16 (API level 36) or higher to be submitted to Google Play (default phone and tablet apps; Wear OS, Automotive, TV, and XR have…",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "android",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Google Play requires targetSdk 36+ for new phone and tablet apps and updates",
        "identifier": "pkg:generic/android/targetSdk"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Meet Google Play's target API level requirement",
          "url": "https://developer.android.com/google/play/requirements/target-sdk"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/android.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/android.target-sdk.new-apps.default-below-36.html#faq",
      "url": "https://velella.sh/offing/rules/android.target-sdk.new-apps.default-below-36.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/android/targetSdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-08-31. Affected versions: vers:intdot/\u003c36. Source: Meet Google Play's target API level requirement (https://developer.android.com/google/play/requirements/target-sdk)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/android/targetSdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "targetSdk 36 or higher (new apps and app updates; default phone and tablet apps)"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/android/targetSdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/android/targetSdk."
          }
        }
      ]
    }
  ]
}
</script>
