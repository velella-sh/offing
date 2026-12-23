# Offing demo tape: Find runtime pins that disagree.
# Record with OFFING_VERSION set and bash demos/build.sh --record drift.
Output docs/demos/drift.gif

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
Set Height 710
Set Framerate 10
Set TypingSpeed 25ms

Hide
Type@1ms 'source demos/colorize.sh && offing_demo_copy tests/fixtures/drift/nodejs/drifted && clear' Enter
Wait@10s /❯ *$/
Show

Type "npx @velella/offing drift ." Enter
Wait+Screen@30s /releases: 18, 22/
Wait@30s /❯ *$/
Sleep 6s
