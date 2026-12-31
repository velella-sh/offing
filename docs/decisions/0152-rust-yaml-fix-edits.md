# 0152: Preserve YAML fix bytes with source edits

Date: 2026-12-31

## Context

O1 compared YAML fixes at Offing `v0.1.9` (`52da4272b3bb7ca75d0ce2c981af70c2c40c07d2`). The reference parser was npm `yaml` 2.9.1. The candidate was Rust `yaml-edit` 0.3.6.

## Decision

O8 should retain the original UTF-8 buffer and apply validated byte-range edits. Use a parser to identify supported YAML structures and locate spans. Port the existing template-aware checks and span selection for Helm, including refusals. Check for stale or overlapping edits before writing and compare complete output bytes, including refusals, against the baseline. `yaml-edit` is a candidate for locating spans in plain YAML. Its mutation and serialization APIs are unsuitable as the general write path.

## Evidence

An out-of-tree probe compared checked-in before/after goldens and the YAML byte pairs produced by the baseline fix and codemod tests. There were 86 distinct changed pairs, including 23 checked-in goldens, one CRLF input, and nine inputs parsed as multiple documents. Both sides of all 86 pairs printed byte-for-byte, and replaying the source edits reproduced all 86 expected outputs. Five pairs reported parse errors as listed below. The probe ran `YamlFile::parse` and `to_string` on both sides, then replayed fixture-derived spans in reverse order against the original buffer. The replay verifies byte preservation once spans are known. The Helm chart case also located its two edit spans independently with `YamlNode::byte_range`.

| Failing input | Observed result |
| --- | --- |
| `tests/fixtures/helm-chart-successor/Chart.yaml` | Both `Mapping::set` and `Scalar::set_value` changed `version: "1.12.1"` to unquoted `version: 4.0.0`. The two parser-located byte edits matched the expected output, including the quotes. |
| `tests/fixtures/codemods/kubernetes/helm-pdb/before/chart/templates/{directive-pdb,indent-pdb,nindent-pdb,pdb,spec-first-pdb}.yaml` | The crate reported unparsed content at the template directive on both sides of each golden. Its recovery tree still printed the original bytes. A successful no-op print alone cannot establish that these inputs are safe to edit through the tree. |

The probe supplies the edit ranges for the general replay. O8 still needs to reproduce them from findings and enforce the baseline's safety checks.
