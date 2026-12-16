---
title: "aws/csi-secrets-store-provider-aws Helm chart is deprecated — dates, impact, migration"
description: "The publisher marks the newest chart version (0.0.4) deprecated."
layout: doc
permalink: "/rules/kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated.html"
image: "/assets/og/kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated.json"
---

# aws/csi-secrets-store-provider-aws Helm chart is deprecated

**Deprecated.** The source gives no day. Source: [aws Helm chart index](https://aws.github.io/eks-charts/index.yaml).

Check a version:

```bash
offing check pkg:generic/helm-chart/aws/csi-secrets-store-provider-aws
```

The publisher marks the newest chart version (0.0.4) deprecated.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `helm-charts` |
| Component | `pkg:generic/helm-chart/aws/csi-secrets-store-provider-aws` |
| Affected versions | `vers:semver/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `helm-deprecated` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated` |

## Sources

- [aws Helm chart index](https://aws.github.io/eks-charts/index.yaml) (accessed 2026-12-05)
- [aws/csi-secrets-store-provider-aws on Artifact Hub](https://artifacthub.io/packages/helm/aws/csi-secrets-store-provider-aws) (accessed 2026-12-05)

## Detected by

No built-in detector reads `helm-charts` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/helm-charts.json).

## Related

### Same ecosystem

- [airbyte/airbyte Helm chart is deprecated](kubernetes.helm-chart.airbyte.airbyte.deprecated.html)
- [argo/argo Helm chart is deprecated](kubernetes.helm-chart.argo.argo.deprecated.html)
- [argo/argocd-applicationset Helm chart is deprecated](kubernetes.helm-chart.argo.argocd-applicationset.deprecated.html)
- [argo/argocd-notifications Helm chart is deprecated](kubernetes.helm-chart.argo.argocd-notifications.deprecated.html)
- [bitnami/dokuwiki Helm chart is deprecated](kubernetes.helm-chart.bitnami.dokuwiki.deprecated.html)
- [bitnami/joomla Helm chart is deprecated](kubernetes.helm-chart.bitnami.joomla.deprecated.html)
- [bitnami/kubeapps Helm chart is deprecated](kubernetes.helm-chart.bitnami.kubeapps.deprecated.html)
- [bitnami/magento Helm chart is deprecated](kubernetes.helm-chart.bitnami.magento.deprecated.html)


## Data

This page is generated from [`registry/helm-charts.json`](https://github.com/velella-sh/offing/blob/main/registry/helm-charts.json), rule `kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated.html",
      "url": "https://velella.sh/offing/rules/kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated.html",
      "headline": "aws/csi-secrets-store-provider-aws Helm chart is deprecated — dates, impact, migration",
      "description": "The publisher marks the newest chart version (0.0.4) deprecated.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "helm-charts",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "aws/csi-secrets-store-provider-aws Helm chart is deprecated",
        "identifier": "pkg:generic/helm-chart/aws/csi-secrets-store-provider-aws"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "aws Helm chart index",
          "url": "https://aws.github.io/eks-charts/index.yaml"
        },
        {
          "@type": "CreativeWork",
          "name": "aws/csi-secrets-store-provider-aws on Artifact Hub",
          "url": "https://artifacthub.io/packages/helm/aws/csi-secrets-store-provider-aws"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/helm-charts.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/helm-chart/aws/csi-secrets-store-provider-aws?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:semver/*. Source: aws Helm chart index (https://aws.github.io/eks-charts/index.yaml)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/helm-chart/aws/csi-secrets-store-provider-aws?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/helm-chart/aws/csi-secrets-store-provider-aws."
          }
        }
      ]
    }
  ]
}
</script>
