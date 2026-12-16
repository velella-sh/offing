---
title: "aws-cdk-aws-cloudfront is deprecated on PyPI — dates, impact, migration"
description: "PyPI lists aws-cdk-aws-cloudfront 1.204.0 as Development Status :: 7 - Inactive."
layout: doc
permalink: "/rules/python.package.aws-cdk-aws-cloudfront.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/python.package.aws-cdk-aws-cloudfront.deprecated.html"
image: "/assets/og/python.package.aws-cdk-aws-cloudfront.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/python.package.aws-cdk-aws-cloudfront.deprecated.json"
---

# aws-cdk-aws-cloudfront is deprecated on PyPI

**Deprecated.** The source gives no day. Source: [aws-cdk-aws-cloudfront latest release metadata](https://pypi.org/pypi/aws-cdk-aws-cloudfront/json).

Check a version:

```bash
offing check pkg:pypi/aws-cdk-aws-cloudfront
```

PyPI lists aws-cdk-aws-cloudfront 1.204.0 as Development Status :: 7 - Inactive.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/aws-cdk-aws-cloudfront` |
| Affected versions | `vers:pypi/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-09 |
| Reviewed | 2026-12-09 by ebb-gates@4, drafted by the `pypi-inactive` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `python.package.aws-cdk-aws-cloudfront.deprecated` |

## Sources

- [aws-cdk-aws-cloudfront latest release metadata](https://pypi.org/pypi/aws-cdk-aws-cloudfront/json) (accessed 2026-12-09)

## Detected by

The `python` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [The aifc module was removed in Python 3.13](python.module.aifc.removed.html)
- [The asynchat module was removed in Python 3.12](python.module.asynchat.removed.html)
- [The asyncore module was removed in Python 3.12](python.module.asyncore.removed.html)
- [The audioop module was removed in Python 3.13](python.module.audioop.removed.html)
- [The cgi module was removed in Python 3.13](python.module.cgi.removed.html)
- [The cgitb module was removed in Python 3.13](python.module.cgitb.removed.html)
- [The chunk module was removed in Python 3.13](python.module.chunk.removed.html)
- [The crypt module was removed in Python 3.13](python.module.crypt.removed.html)


## Data

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.aws-cdk-aws-cloudfront.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.aws-cdk-aws-cloudfront.deprecated.html",
      "url": "https://velella.sh/offing/rules/python.package.aws-cdk-aws-cloudfront.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.aws-cdk-aws-cloudfront.deprecated.html",
      "headline": "aws-cdk-aws-cloudfront is deprecated on PyPI — dates, impact, migration",
      "description": "PyPI lists aws-cdk-aws-cloudfront 1.204.0 as Development Status :: 7 - Inactive.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "aws-cdk-aws-cloudfront is deprecated on PyPI",
        "identifier": "pkg:pypi/aws-cdk-aws-cloudfront"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "aws-cdk-aws-cloudfront latest release metadata",
          "url": "https://pypi.org/pypi/aws-cdk-aws-cloudfront/json"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/python.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/python.package.aws-cdk-aws-cloudfront.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.aws-cdk-aws-cloudfront.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/aws-cdk-aws-cloudfront?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:pypi/*. Source: aws-cdk-aws-cloudfront latest release metadata (https://pypi.org/pypi/aws-cdk-aws-cloudfront/json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/aws-cdk-aws-cloudfront?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/aws-cdk-aws-cloudfront."
          }
        }
      ]
    }
  ]
}
</script>
