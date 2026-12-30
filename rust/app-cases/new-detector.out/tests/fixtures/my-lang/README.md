# My lang fixtures

Each directory here is a small repository that the my-lang detector scans in `tests/my-lang-detector.test.ts`.

| Directory | Contains | Expected |
| --- | --- | --- |
| `zero/` | A repository with my-lang declarations that are all supported | no findings |
| `malformed/` | Broken or truncated my-lang declarations | no findings, and no crash |

Add one directory per rule, with a declaration the rule should report, and assert its exact findings in the test.
Keep fixtures tiny, and write only what the detector reads. Fixtures are scanned as untrusted input.
