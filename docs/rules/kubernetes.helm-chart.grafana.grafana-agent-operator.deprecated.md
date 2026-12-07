---
title: "grafana/grafana-agent-operator Helm chart is deprecated — dates, impact, migration"
description: "The publisher marks the newest chart version (0.5.2) deprecated."
layout: doc
permalink: "/rules/kubernetes.helm-chart.grafana.grafana-agent-operator.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/kubernetes.helm-chart.grafana.grafana-agent-operator.deprecated.html"
image: "/assets/og/kubernetes.helm-chart.grafana.grafana-agent-operator.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/kubernetes.helm-chart.grafana.grafana-agent-operator.deprecated.json"
---

# grafana/grafana-agent-operator Helm chart is deprecated

**Deprecated.** The source gives no day. Source: [grafana Helm chart index](https://grafana.github.io/helm-charts/index.yaml).

Check a version:

```bash
offing check pkg:generic/helm-chart/grafana/grafana-agent-operator
```

The publisher marks the newest chart version (0.5.2) deprecated.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `kubernetes` |
| Component | `pkg:generic/helm-chart/grafana/grafana-agent-operator` |
| Affected versions | `vers:semver/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `helm-deprecated` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `kubernetes.helm-chart.grafana.grafana-agent-operator.deprecated` |

## Sources

- [grafana Helm chart index](https://grafana.github.io/helm-charts/index.yaml) (accessed 2026-12-05)
- [grafana/grafana-agent-operator on Artifact Hub](https://artifacthub.io/packages/helm/grafana/grafana-agent-operator) (accessed 2026-12-05)

## Detected by

The [`kubernetes`](../detectors/kubernetes.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [MutatingWebhookConfiguration admissionregistration.k8s.io/v1beta1 is no longer served](kubernetes.admissionregistration-k8s-io.mutatingwebhookconfiguration.v1beta1.removed.html)
- [ValidatingWebhookConfiguration admissionregistration.k8s.io/v1beta1 is no longer served](kubernetes.admissionregistration-k8s-io.validatingwebhookconfiguration.v1beta1.removed.html)
- [EKS 1.30 and earlier clusters are past end of extended support](kubernetes.amazon-eks.1-30-and-older.html)
- [EKS 1.31 cluster is past end of standard support](kubernetes.amazon-eks.1-31.html)
- [EKS 1.32 cluster is past end of standard support](kubernetes.amazon-eks.1-32.html)
- [EKS 1.33 cluster is past end of standard support](kubernetes.amazon-eks.1-33.html)
- [EKS 1.34 cluster is scheduled to leave standard support](kubernetes.amazon-eks.1-34.html)
- [EKS 1.35 cluster is scheduled to leave standard support](kubernetes.amazon-eks.1-35.html)


## Data

This page is generated from [`registry/kubernetes.json`](https://github.com/velella-sh/offing/blob/main/registry/kubernetes.json), rule `kubernetes.helm-chart.grafana.grafana-agent-operator.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/kubernetes.helm-chart.grafana.grafana-agent-operator.deprecated.html",
      "url": "https://velella.sh/offing/rules/kubernetes.helm-chart.grafana.grafana-agent-operator.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/kubernetes.helm-chart.grafana.grafana-agent-operator.deprecated.html",
      "headline": "grafana/grafana-agent-operator Helm chart is deprecated — dates, impact, migration",
      "description": "The publisher marks the newest chart version (0.5.2) deprecated.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "kubernetes",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "grafana/grafana-agent-operator Helm chart is deprecated",
        "identifier": "pkg:generic/helm-chart/grafana/grafana-agent-operator"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "grafana Helm chart index",
          "url": "https://grafana.github.io/helm-charts/index.yaml"
        },
        {
          "@type": "CreativeWork",
          "name": "grafana/grafana-agent-operator on Artifact Hub",
          "url": "https://artifacthub.io/packages/helm/grafana/grafana-agent-operator"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/kubernetes.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/kubernetes.helm-chart.grafana.grafana-agent-operator.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/kubernetes.helm-chart.grafana.grafana-agent-operator.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/helm-chart/grafana/grafana-agent-operator?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:semver/*. Source: grafana Helm chart index (https://grafana.github.io/helm-charts/index.yaml)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/helm-chart/grafana/grafana-agent-operator?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/helm-chart/grafana/grafana-agent-operator."
          }
        }
      ]
    }
  ]
}
</script>
