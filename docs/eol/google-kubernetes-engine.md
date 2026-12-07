---
title: "Is Google Kubernetes Engine end of life? — versions, dates, sources"
description: "Some Google Kubernetes Engine releases are end of life. GKE 1.31 cluster is past end of extended support as of 2026-10-22."
permalink: "/eol/google-kubernetes-engine.html"
canonical_url: "https://velella.sh/offing/eol/google-kubernetes-engine.html"
---

# Is Google Kubernetes Engine end of life?

**Some Google Kubernetes Engine releases are end of life.** GKE 1.31 cluster is past end of extended support as of 2026-10-22. This page lists 17 reviewed lifecycle rules for `pkg:generic/google-gke`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:generic/google-gke
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [GKE 1.31 cluster is past end of extended support](../rules/kubernetes.google-gke.1.31.html) | End of life | 2026-10-22 | `vers:semver/>=1.31.0\|<1.32.0` | [GKE versioning and support](https://cloud.google.com/kubernetes-engine/versioning), [GKE release schedule](https://cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [GKE 1.30 cluster is past end of extended support](../rules/kubernetes.google-gke.1.30.html) | End of life | 2026-07-30 | `vers:semver/>=1.30.0\|<1.31.0` | [GKE versioning and support](https://cloud.google.com/kubernetes-engine/versioning), [GKE release schedule](https://cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [GKE 1.29 and earlier clusters are no longer supported](../rules/kubernetes.google-gke.1.29-and-older.html) | End of life | The source gives no day | `vers:semver/<1.30.0` | [GKE versioning and support](https://cloud.google.com/kubernetes-engine/versioning), [GKE release schedule](https://cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [GKE 1.33 cluster is past end of standard support](../rules/kubernetes.google-gke.1.33.html) | End of support | 2026-08-12 | `vers:semver/>=1.33.0\|<1.34.0` | [GKE versioning and support](https://cloud.google.com/kubernetes-engine/versioning), [GKE release schedule](https://cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [GKE 1.32 cluster is past end of standard support](../rules/kubernetes.google-gke.1.32.html) | End of support | 2026-04-27 | `vers:semver/>=1.32.0\|<1.33.0` | [GKE versioning and support](https://cloud.google.com/kubernetes-engine/versioning), [GKE release schedule](https://cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [Google Kubernetes Engine 1.31 reaches the end of standard support](../rules/kubernetes.managed.google-gke.1.31.0.standard.html) | End of support | 2026-01-16 | `vers:semver/>=1.31.0\|<1.32.0` | [Google Kubernetes Engine calendar, 1.31: standard support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [Google Kubernetes Engine 1.37 reaches the end of extended support](../rules/kubernetes.managed.google-gke.1.37.0.extended.html) | End of extended support | 2028-10-22 | `vers:semver/>=1.37.0\|<1.38.0` | [Google Kubernetes Engine calendar, 1.37: extended support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [Google Kubernetes Engine 1.36 reaches the end of extended support](../rules/kubernetes.managed.google-gke.1.36.0.extended.html) | End of extended support | 2028-06-09 | `vers:semver/>=1.36.0\|<1.37.0` | [Google Kubernetes Engine calendar, 1.36: extended support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [Google Kubernetes Engine 1.35 reaches the end of extended support](../rules/kubernetes.managed.google-gke.1.35.0.extended.html) | End of extended support | 2028-02-11 | `vers:semver/>=1.35.0\|<1.36.0` | [Google Kubernetes Engine calendar, 1.35: extended support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [Google Kubernetes Engine 1.34 reaches the end of extended support](../rules/kubernetes.managed.google-gke.1.34.0.extended.html) | End of extended support | 2027-11-25 | `vers:semver/>=1.34.0\|<1.35.0` | [Google Kubernetes Engine calendar, 1.34: extended support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [Google Kubernetes Engine 1.33 reaches the end of extended support](../rules/kubernetes.managed.google-gke.1.33.0.extended.html) | End of extended support | 2027-06-12 | `vers:semver/>=1.33.0\|<1.34.0` | [Google Kubernetes Engine calendar, 1.33: extended support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [Google Kubernetes Engine 1.32 reaches the end of extended support](../rules/kubernetes.managed.google-gke.1.32.0.extended.html) | End of extended support | 2027-02-11 | `vers:semver/>=1.32.0\|<1.33.0` | [Google Kubernetes Engine calendar, 1.32: extended support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [Google Kubernetes Engine 1.31 reaches the end of extended support](../rules/kubernetes.managed.google-gke.1.31.0.extended.html) | End of extended support | 2026-10-22 | `vers:semver/>=1.31.0\|<1.32.0` | [Google Kubernetes Engine calendar, 1.31: extended support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [Google Kubernetes Engine 1.37 reaches the end of standard support](../rules/kubernetes.managed.google-gke.1.37.0.standard.html) | Scheduled end of life | 2027-12-22 | `vers:semver/>=1.37.0\|<1.38.0` | [Google Kubernetes Engine calendar, 1.37: standard support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [Google Kubernetes Engine 1.36 reaches the end of standard support](../rules/kubernetes.managed.google-gke.1.36.0.standard.html) | Scheduled end of life | 2027-08-09 | `vers:semver/>=1.36.0\|<1.37.0` | [Google Kubernetes Engine calendar, 1.36: standard support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [Google Kubernetes Engine 1.35 reaches the end of standard support](../rules/kubernetes.managed.google-gke.1.35.0.standard.html) | Scheduled end of life | 2027-04-11 | `vers:semver/>=1.35.0\|<1.36.0` | [Google Kubernetes Engine calendar, 1.35: standard support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) |
| [Google Kubernetes Engine 1.34 reaches the end of standard support](../rules/kubernetes.managed.google-gke.1.34.0.standard.html) | Scheduled end of life | 2027-01-25 | `vers:semver/>=1.34.0\|<1.35.0` | [Google Kubernetes Engine calendar, 1.34: standard support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/google-kubernetes-engine.html#faq",
  "url": "https://velella.sh/offing/eol/google-kubernetes-engine.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Google Kubernetes Engine end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Google Kubernetes Engine releases are end of life. GKE 1.31 cluster is past end of extended support as of 2026-10-22. This page lists 17 reviewed lifecycle rules for pkg:generic/google-gke, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Google Kubernetes Engine?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:generic/google-gke."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Google Kubernetes Engine dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
