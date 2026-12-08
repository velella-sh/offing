# Record with OFFING_VERSION set and bash demos/build.sh --record guard.
Output docs/demos/guard.gif

Require node
Require bash

Set Shell "bash"
Set FontFamily "JetBrains Mono"
Set FontSize 17
Set LineHeight 1.1
Set Width 1400
Set Height 730
Set Padding 28
Set Margin 56
Set MarginFill "demos/frame.png"
Set BorderRadius 14
Set WindowBar Colorful
Set Theme {"name":"Kanagawa","black":"#16161d","red":"#c34043","green":"#76946a","yellow":"#c0a36e","blue":"#7e9cd8","magenta":"#957fb8","cyan":"#6a9589","white":"#c8c093","brightBlack":"#727169","brightRed":"#e82424","brightGreen":"#98bb6c","brightYellow":"#e6c384","brightBlue":"#7fb4ca","brightMagenta":"#938aa9","brightCyan":"#7aa89f","brightWhite":"#dcd7ba","background":"#1f1f28","foreground":"#dcd7ba","selection":"#2d4f67","cursor":"#c8c093"}
Set Framerate 15
Set TypingSpeed 25ms
Set CursorBlink false

Hide
Type@1ms 'source demos/colorize.sh && clear' Enter
Wait@10s /❯ *$/
Show
Sleep 1s

Type "offing guard --data-version bundled npm install --dry-run --offline request@2.88.2" Enter
Wait+Screen@10s /request is deprecated/
Wait@10s /❯ *$/
Sleep 8s
Hide
Type@1ms "guard_status=$?" Enter
Wait@10s /❯ *$/
Ctrl+l
Show

Type `node -e 'fetch("data:,OK").then(r => r.text()).then(console.log)'` Enter
Wait+Screen@10s /(?m)^OK *$/
Wait@10s /❯ *$/
Sleep 9s
Hide
Type@1ms '[[ $? == 0 && $guard_status == 1 ]] && echo "guard-demo: ok"' Enter
Wait+Screen@10s /(?m)^guard-demo: ok *$/

# Caption 00:00:00,000 --> 00:00:03,300
# | offing guard --data-version bundled npm install
# | --dry-run --offline request@2.88.2

# Caption 00:00:03,300 --> 00:00:07,400
# | offing guard: refused to run npm (1 blocked, --fail-on high).
# | pkg:npm/request@2.88.2 — request is deprecated

# Caption 00:00:07,400 --> 00:00:11,200
# | Replacement: Native fetch or a maintained HTTP client
# | Evidence: https://www.npmjs.com/package/request

# Caption 00:00:11,200 --> 00:00:13,300
# | node -e 'fetch("data:,OK").then(r => r.text()).then(console.log)'

# Caption 00:00:13,300 --> 00:00:22,000
# | OK
