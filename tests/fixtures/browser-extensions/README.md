# Browser extensions fixtures

Each directory here is a small extension that the browser-extensions detector scans in `tests/browser-extensions-detector.test.ts`.

| Directory | Contains | Expected |
| --- | --- | --- |
| `zero/` | A current Manifest V3 extension | no findings |
| `malformed/` | A truncated manifest | no findings, and no crash |
| `mv2/` | A Manifest V2 extension with comments | the Chrome and Edge Manifest V2 rules |
| `mv3-keys/` | A Manifest V3 extension with replaced and deprecated keys | one finding per key |
