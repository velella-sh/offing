# Replay an excerpt of the review recorded by #887.
# Source build: 4a7f627c65ba4c420ab54bbafd4426a1e0998b7f
# Reviewed commit: 7b9d2916d2efc3e07e05c16fd7e7834484d07b80
# Run: https://github.com/velella-sh/offing-review-sandbox/actions/runs/47512985290
# Inline comment: https://github.com/velella-sh/offing-review-sandbox/pull/1#discussion_r4810657386
# Replay | Recorded GitHub review by github-actions[bot]
# Replay | package.json:5 (added line)
# Replay |
# Replay | request is deprecated
# Replay |
# Replay | Replacement: Native fetch or a maintained HTTP client
# Replay |
# Replay | Source: https://www.npmjs.com/package/request
Output docs/demos/agent-review.gif

Require node
Require bash

Set Shell "bash"
Set Theme "Kanagawa"
Set FontFamily "JetBrains Mono"
Set FontSize 23
Set Width 1280
Set Height 540
Set Padding 36
Set Framerate 12
Set TypingSpeed 35ms
Set CursorBlink false

Hide
Type@1ms 'source demos/colorize.sh && replay=$(mktemp -d "${TMPDIR:-/tmp}/offing-review-demo.XXXXXX") && sed -n "s/^# Replay | *//p" demos/agent-review.tape > "$replay/agent-review.txt" && cd "$replay" && clear' Enter
Wait@10s /❯ *$/
Show
Type "cat agent-review.txt" Enter
Wait+Screen@10s /package.json:5/
Wait+Screen@10s /request is deprecated/
Wait+Screen@10s /Native fetch or a maintained HTTP client/
Wait+Screen@10s /www.npmjs.com\/package\/request/
Wait@10s /❯ *$/
Sleep 8s

# Caption 00:00:00,000 --> 00:00:01,000
# | Open the recorded GitHub review.
# Caption 00:00:01,000 --> 00:00:08,000
# | Offing flags request as deprecated on the added package.json line.
# | The review suggests native fetch or a maintained HTTP client.
