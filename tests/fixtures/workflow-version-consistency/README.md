# Expected Actions divergence

The base contains twenty `actions/setup-node@v4` declarations and one matching release declaration. If the release declaration alone changes to v5, its path and line are an introduced divergence. An `# offing: upgrade-exception` comment on that declaration suppresses this result. A separate Action subpath or a pre-existing divergent ref that did not participate in this change stays outside the report.
