# Offing demo tape: The README hero. See what is ending, then preview the fix.
# Standalone recording: rendered with VHS 0.12.1 on linux/amd64 using the checkout CLI and bundled data.

Output docs/assets/demos/hero.gif

Require node
Require bash

Set Shell "bash"
Set FontFamily "JetBrains Mono"
Set FontSize 19
Set LineHeight 1.15
Set Width 1440
Set Height 760
Set Padding 28
Set Margin 48
Set MarginFill "demos/frame.png"
Set BorderRadius 14
Set WindowBar Colorful
Set Theme {"name":"Kanagawa","black":"#16161d","red":"#c34043","green":"#76946a","yellow":"#c0a36e","blue":"#7e9cd8","magenta":"#957fb8","cyan":"#6a9589","white":"#c8c093","brightBlack":"#727169","brightRed":"#e82424","brightGreen":"#98bb6c","brightYellow":"#e6c384","brightBlue":"#7fb4ca","brightMagenta":"#938aa9","brightCyan":"#7aa89f","brightWhite":"#dcd7ba","background":"#1f1f28","foreground":"#dcd7ba","selection":"#2d4f67","cursor":"#c8c093"}
Set TypingSpeed 45ms
Set CursorBlink false

Hide
Type "source demos/colorize.sh" Enter
Type "offing_demo_repository" Enter
Type "clear" Enter
Show

Type "npx @velella/offing scan . --fail-on none" Enter
Wait@30s /❯ *$/
Sleep 3.5

Hide
Type "clear" Enter
Show

Type "npx @velella/offing fix . --dry-run" Enter
Wait@30s /❯ *$/
Sleep 3.5
