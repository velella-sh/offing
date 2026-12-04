# Ebb 0.2.1 corpus review

Ebb 0.2.1 adds lifecycle notices for scheduled runtime support changes, updates the release-line rules for GitHub Actions, and separates retired artifact and cache releases from newer releases running on an older Node.js runtime. Updated expectations cite the exact line at the pinned commit and the rule's source. The unavailable AgentGuard commit was replaced with a reachable commit from the same repository and its evidence was reviewed at the new pin.

Some previously clean repositories now have legitimate findings. To restore the existing stable evidence minimum, we froze default-branch pins from GitHub search before scanning. The searches walked the `cmake` topic (C++, 5–200 stars), `postgres:17` in `compose.yml`, and the `deno` topic (5–200 stars). We excluded forks, archives, existing corpus entries, and repositories larger than 16,000 KB. For each ecosystem we kept the first needed pins in search order with no findings and an ecosystem manifest in the checkout.

| Ecosystem | Repository | Reviewed manifest |
| --- | --- | --- |
| C++ | `pschatzmann/arduino-audio-driver` | `CMakeLists.txt` |
| Database | `turicas/rows` | `compose.yml` |
| Database | `jenkins-infra/plugin-health-scoring` | `compose.yml` |
| Deno | `OliverBrotchie/optionals` | `deno.json` |
| Deno | `kawarimidoll/deno-github-contributions-api` | `deno.jsonc` |
