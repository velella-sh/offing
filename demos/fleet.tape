# Offing demo: inspect a saved Fleet capture from the 20-repository campaign fixture.
# The historical as-of date puts the recorded Node.js 18 deadline in the first bucket.
# Once 0.1.2 is published: OFFING_VERSION=0.1.2 bash demos/build.sh --record fleet.
# Standalone recording
Output docs/demos/fleet.gif

Require node
Require bash

Set Shell "bash"
Set Theme "Kanagawa"
Set FontFamily "JetBrains Mono"
Set FontSize 17
Set LineHeight 1.0
Set Width 1440
Set Height 950
Set Padding 36
Set Framerate 12
Set TypingSpeed 35ms
Set CursorBlink false

Hide
Type@1ms 'source demos/colorize.sh && project=$(mktemp -d "${TMPDIR:-/tmp}/offing-fleet-demo.XXXXXX") && cp tests/fixtures/campaign-20/fleet.json "$project/" && cd "$project" && clear' Enter
Wait@10s /❯ *$/
Show

Type "# Replay a saved Fleet capture from the campaign fixture" Enter
Type "npx @velella/offing forecast --fleet fleet.json --by owner --as-of 2025-03-01" Enter
Wait+Screen@15s /as of 2025-03-01 \(by owner\)/
Wait+Screen@10s /20 repositories in scope, 0 without scan evidence/
Wait+Screen@10s /@fixture\/platform/
Wait+Screen@10s /0–3 months: 6/
Wait+Screen@10s /@fixture\/runtime/
Wait+Screen@10s /0–3 months: 14/
Wait@10s /❯ *$/
Sleep 5s
