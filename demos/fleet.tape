# Offing demo tape: Forecast a saved Fleet capture from the 20-repository campaign fixture.
# Record with OFFING_VERSION set and bash demos/build.sh --record fleet.
Output docs/demos/fleet.gif

Require node
Require bash

Set Shell "bash"
Set Theme {"name":"Kanagawa","black":"#16161d","red":"#c34043","green":"#76946a","yellow":"#c0a36e","blue":"#7e9cd8","magenta":"#957fb8","cyan":"#6a9589","white":"#c8c093","brightBlack":"#727169","brightRed":"#e82424","brightGreen":"#98bb6c","brightYellow":"#e6c384","brightBlue":"#7fb4ca","brightMagenta":"#938aa9","brightCyan":"#7aa89f","brightWhite":"#dcd7ba","background":"#1f1f28","foreground":"#dcd7ba","selection":"#2d4f67","cursor":"#c8c093"}
Set FontFamily "JetBrains Mono"
Set FontSize 17
Set LineHeight 1.1
Set Width 1400
Set Padding 28
Set Margin 56
Set MarginFill "demos/frame.png"
Set BorderRadius 14
Set WindowBar Colorful
Set CursorBlink false
Set Height 1100
Set Framerate 10
Set TypingSpeed 25ms

Hide
Type@1ms 'source demos/colorize.sh && offing_demo_copy tests/fixtures/campaign-20 && clear' Enter
Wait@10s /❯ *$/
Show

Type "# Replay a saved Fleet capture from the campaign fixture" Enter
Wait@30s /❯ *$/
Type "npx @velella/offing forecast --fleet fleet.json --by owner --as-of 2025-03-01" Enter
Wait+Screen@30s /0–3 months: 14/
Wait@30s /❯ *$/
Sleep 6s
