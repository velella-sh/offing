---
title: "Azure App Service ended support for .NET 8 on 2026-11-10 — dates, impact, migration"
description: "Azure App Service follows the community support timeline for its runtime stacks. .NET 8 reached end of support on November 10, 2026."
layout: doc
permalink: "/rules/serverless.azure-app-service.dotnet-8-0.html"
canonical_url: "https://velella.sh/offing/rules/serverless.azure-app-service.dotnet-8-0.html"
image: "/assets/og/serverless.azure-app-service.dotnet-8-0.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/serverless.azure-app-service.dotnet-8-0.json"
---

# Azure App Service ended support for .NET 8 on 2026-11-10

**End of support** as of 2026-11-10. Replacement: App Service .NET 10 or later. Source: [Language runtime support policy for Azure App Service](https://learn.microsoft.com/en-us/azure/app-service/language-support-policy).

Check a version:

```bash
offing check pkg:generic/azure-app-service/dotnet
```

Azure App Service follows the community support timeline for its runtime stacks. .NET 8 reached end of support on November 10, 2026. Apps using .NET 8 continue to run, but Azure App Service no longer provides security patches or related support for that runtime.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | low |
| Ecosystem | `serverless` |
| Component | `pkg:generic/azure-app-service/dotnet` |
| Affected versions | `vers:semver/>=8.0.0\|<9.0.0` |
| Date from the source | 2026-11-10 |
| Replacement | App Service .NET 10 or later |
| Evidence last seen | 2026-11-03 |
| Reviewed | 2026-12-09 by ebb-gates@5 |
| Review due | 2027-03-09 (90 days after the last review) |
| Rule ID | `serverless.azure-app-service.dotnet-8-0` |

## Sources

- [Language runtime support policy for Azure App Service](https://learn.microsoft.com/en-us/azure/app-service/language-support-policy) (accessed 2026-12-09)
- [.NET releases index and end-of-support dates](https://raw.githubusercontent.com/dotnet/core/main/release-notes/releases-index.json) (accessed 2026-12-09)
- [Deploy .NET 10 to Azure App Service](https://learn.microsoft.com/en-us/azure/app-service/quickstart-dotnetcore) (accessed 2026-12-09)

## Migration

**Constraints**

- App Service follows the community end-of-support date for each language stack and stops providing security patches and related support for that runtime version past the date.
- The platform controls the minor and patch version of a managed stack, so raising the stack version is the only way to get a patched runtime.
- The stack is declared in siteConfig.linuxFxVersion on Linux and siteConfig.windowsFxVersion on Windows; both are set with az webapp config set.

**Steps**

1. **Raise the App Service language stack.** Set dotnet to a supported stack version (see the replacement) with az webapp config set --linux-fx-version or --windows-fx-version, then redeploy the app.
2. **Align the stack declaration.** Change the same stack in the deployment source too - the siteConfig resource in an Azure Resource Manager template, the azurerm_linux_web_app linux_fx_version or azurerm_windows_web_app windows_fx_version in Terraform, and the Bicep equivalent - so the next deployment does not reset dotnet.

**Verification**

- `az webapp config show --resource-group <group> --name <app> --query linuxFxVersion`: Confirm the app reports the new stack version.
- `az webapp restart --resource-group <group> --name <app> && az webapp log tail --resource-group <group> --name <app>`: Restart the app and watch the startup log for runtime errors on the new stack.

## Detected by

The `serverless` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [App Service .NET 6 stack is past end of support](serverless.azure-app-service.dotnet-6-0.html)
- [App Service .NET 7 stack is past end of support](serverless.azure-app-service.dotnet-7-0.html)
- [App Service .NET stacks older than 6.0 are past end of support](serverless.azure-app-service.dotnet-below-6-0.html)

### Same ecosystem

- [AWS Lambda .NET 10 runtime reaches end of life on 2028-11-14](serverless.aws-lambda.dotnet10.html)
- [AWS Lambda .NET 5 (container only) runtime is end-of-life](serverless.aws-lambda.dotnet5.0.html)
- [AWS Lambda .NET 6 runtime is end-of-life](serverless.aws-lambda.dotnet6.html)
- [AWS Lambda .NET 7 (container only) runtime is end-of-life](serverless.aws-lambda.dotnet7.html)
- [AWS Lambda .NET 8 runtime reaches end of life on 2026-11-10](serverless.aws-lambda.dotnet8.html)
- [AWS Lambda .NET 9 (container only) runtime reaches end of life on 2026-11-10](serverless.aws-lambda.dotnet9.html)
- [AWS Lambda .NET Core 1.0 runtime is end-of-life](serverless.aws-lambda.dotnetcore1.0.html)
- [AWS Lambda .NET Core 2.0 runtime is end-of-life](serverless.aws-lambda.dotnetcore2.0.html)


## Data

This page is generated from [`registry/serverless.json`](https://github.com/velella-sh/offing/blob/main/registry/serverless.json), rule `serverless.azure-app-service.dotnet-8-0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/serverless.azure-app-service.dotnet-8-0.html",
      "url": "https://velella.sh/offing/rules/serverless.azure-app-service.dotnet-8-0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/serverless.azure-app-service.dotnet-8-0.html",
      "headline": "Azure App Service ended support for .NET 8 on 2026-11-10 — dates, impact, migration",
      "description": "Azure App Service follows the community support timeline for its runtime stacks. .NET 8 reached end of support on November 10, 2026.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "end-of-support",
        "serverless",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Azure App Service ended support for .NET 8 on 2026-11-10",
        "identifier": "pkg:generic/azure-app-service/dotnet"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Language runtime support policy for Azure App Service",
          "url": "https://learn.microsoft.com/en-us/azure/app-service/language-support-policy"
        },
        {
          "@type": "CreativeWork",
          "name": ".NET releases index and end-of-support dates",
          "url": "https://raw.githubusercontent.com/dotnet/core/main/release-notes/releases-index.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Deploy .NET 10 to Azure App Service",
          "url": "https://learn.microsoft.com/en-us/azure/app-service/quickstart-dotnetcore"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/serverless.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/serverless.azure-app-service.dotnet-8-0.html#faq",
      "url": "https://velella.sh/offing/rules/serverless.azure-app-service.dotnet-8-0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/azure-app-service/dotnet?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-11-10. Affected versions: vers:semver/>=8.0.0|\u003c9.0.0. Source: Language runtime support policy for Azure App Service (https://learn.microsoft.com/en-us/azure/app-service/language-support-policy)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/azure-app-service/dotnet?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "App Service .NET 10 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/azure-app-service/dotnet?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/azure-app-service/dotnet."
          }
        }
      ]
    }
  ]
}
</script>
