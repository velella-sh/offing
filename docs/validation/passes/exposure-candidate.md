---
title: Exposure ranking candidate pass
---

# Exposure ranking candidate pass

A candidate build of [exposure ranking v1](../../spec/exposure/v1.md) scanned pinned public repositories from the corpus with the bundled data: for each of the Node, Python, Ruby, and Go buckets, the first six by file name whose expected findings include a package. It checks that no finding with usage is left out. The published release still needs the same pass.

"Used" is `exploitable`, "not measured" is `in_triage`, and "hidden with usage" counts omitted findings that carry any usage.

| Repository | All findings | Listed by default | Used | Not measured | Omitted | Hidden with usage |
| --- | --- | --- | --- | --- | --- | --- |
| [expressjs/express](https://github.com/expressjs/express/tree/a419aa7350389a275ab45fde2e849ed1f02449ef) | 16 | 16 | 0 | 16 | 0 | 0 |
| [sindresorhus/got](https://github.com/sindresorhus/got/tree/05b4476913da39a47dd8e20d29e250f28b0a6dca) | 4 | 4 | 1 | 3 | 0 | 0 |
| [fastify/fastify](https://github.com/fastify/fastify/tree/f736849a10a9b2ca57fb09437feb8294cda76234) | 13 | 13 | 0 | 13 | 0 | 0 |
| [edwardm/ECORE-JS-Page-Down-Progress](https://github.com/edwardm/ECORE-JS-Page-Down-Progress/tree/66b9c59bf6ea9775e960c365f96bb62cc523114b) | 26 | 24 | 0 | 24 | 2 | 0 |
| [warengonzaga/fork-corner](https://github.com/warengonzaga/fork-corner/tree/996156beb522c2cbb10f735d8a92d884178e1a42) | 22 | 22 | 2 | 20 | 0 | 0 |
| [auth0/db-connections-templates](https://github.com/auth0/db-connections-templates/tree/d169ed32e87f5d42fece97e83fd83cd9c66d5bcb) | 27 | 27 | 1 | 26 | 0 | 0 |
| [encode/httpx](https://github.com/encode/httpx/tree/b5addb64f0161ff6bfe94c124ef76f6a1fba5254) | 12 | 12 | 0 | 12 | 0 | 0 |
| [marcelomarkus/b-fast](https://github.com/marcelomarkus/b-fast/tree/819baed5d20420ca8d2935945300f1536d3f8783) | 27 | 27 | 1 | 26 | 0 | 0 |
| [jmanteau/fastapi-topaz](https://github.com/jmanteau/fastapi-topaz/tree/a78c9caa3db515ac018991d99754b12c83e8e69b) | 21 | 21 | 0 | 21 | 0 | 0 |
| [LAION-AI/natural_voice_assistant](https://github.com/LAION-AI/natural_voice_assistant/tree/c12a1a71e16f8433f3f32e2bc5840f1d5f04099e) | 1 | 1 | 0 | 1 | 0 | 0 |
| [SqueezeAILab/TinyAgent](https://github.com/SqueezeAILab/TinyAgent/tree/cc45c0e842f5d163c3df1c8f41d60e90e005867d) | 1 | 1 | 0 | 1 | 0 | 0 |
| [tappi287/openvr_fsr_app](https://github.com/tappi287/openvr_fsr_app/tree/af0fdc2f835fab414e7c0e892ca039821a41f08d) | 45 | 45 | 2 | 43 | 0 | 0 |
| [Netflix-Skunkworks/Scumblr](https://github.com/Netflix-Skunkworks/Scumblr/tree/66ed69a91c65527010f970a746a87557bf9b0856) | 3 | 3 | 0 | 3 | 0 | 0 |
| [snibox/snibox](https://github.com/snibox/snibox/tree/c756dfffbf2cda8a33a66c2bc4d7da0584fcbcbe) | 45 | 45 | 0 | 45 | 0 | 0 |
| [oblador/react-native-shimmer](https://github.com/oblador/react-native-shimmer/tree/f1c379a3f33627ec255474c3b4a1730bdfbb95c3) | 5 | 5 | 0 | 5 | 0 | 0 |
| [yasslab/sample_apps](https://github.com/yasslab/sample_apps/tree/857807bbcec4bf7dc3ae76c2b864800673a01d5f) | 335 | 335 | 0 | 335 | 0 | 0 |
| [iou90/react-native-autoheight-webview](https://github.com/iou90/react-native-autoheight-webview/tree/ef4c7b161d121f7796a744d9df8a1b9c9a77ed36) | 12 | 11 | 0 | 11 | 1 | 0 |
| [CommE2E/comm](https://github.com/CommE2E/comm/tree/5a41815bf14eeff05c1515c5cd03ebf06fd109f4) | 265 | 265 | 1 | 264 | 0 | 0 |
| [charmbracelet/bubbletea](https://github.com/charmbracelet/bubbletea/tree/73b6d91ac1c3854dd4af046ab5f9e51d3b3b4290) | 5 | 5 | 0 | 5 | 0 | 0 |
| [go-kit/kit](https://github.com/go-kit/kit/tree/78fbbceece7bbcf073bee814a7772f4397ea756c) | 5 | 5 | 0 | 5 | 0 | 0 |
| [gophish/gophish](https://github.com/gophish/gophish/tree/95618469799295e2c0fec980805a2dfbb818816b) | 35 | 35 | 0 | 35 | 0 | 0 |
| [golang/groupcache](https://github.com/golang/groupcache/tree/2c02b8208cf8c02a3e358cb1d9b60950647543fc) | 2 | 2 | 0 | 2 | 0 | 0 |
| [dinedal/textql](https://github.com/dinedal/textql/tree/e6545d501ca9c523110526e7b842d9301451e159) | 5 | 5 | 0 | 5 | 0 | 0 |
| [apex/up](https://github.com/apex/up/tree/66dbf6d5e8362e1bb008213845a6e01f95917f59) | 2 | 2 | 0 | 2 | 0 | 0 |

## What was left out

| Repository | Rules | Reason |
| --- | --- | --- |
| edwardm/ECORE-JS-Page-Down-Progress | `npm.package.node-sass.deprecated`, `npm.package.node-sass.eol` | `code_not_reachable` |
| iou90/react-native-autoheight-webview | `npm.package.babel-eslint.deprecated` | `code_not_reachable` |

Each omission was checked by searching the checkout for the package name: none is imported, run from a script, or named in a configuration file.

## Found while running this pass

An earlier build left out packages that three repositories use: `vue` imported as `vue/dist/vue.esm`, and `babel-eslint` named as an ESLint parser. An npm package that code or configuration names now stays `in_triage`.
