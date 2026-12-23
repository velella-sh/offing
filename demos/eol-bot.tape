# Offing demo tape: Replay a recorded migration the way the weekly bot runs it.
# Candidate recording
# Render with bash demos/build.sh --candidate.
Output docs/demos/eol-bot.gif

Require node
Require bash
Require docker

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
Set Height 770
Set Framerate 10
Set TypingSpeed 25ms

Hide
Type@1ms 'source demos/colorize.sh && offing_demo_autopilot && cp "$OLDPWD/templates/workflows/offing-autopilot.yml" ../workflow.yml && clear' Enter
Wait@10s /❯ *$/
Show

Type "# Candidate build, recorded replay. No model is running." Enter
Wait@30s /❯ *$/
Type "grep -A2 schedule: ../workflow.yml" Enter
Wait+Screen@30s /cron/
Wait@30s /❯ *$/
Sleep 3s
Hide
Type "clear" Enter
Show

Type "npx @velella/offing autopilot . --agent replay --run-replay ../turns.json" Enter
Wait+Screen@90s /Replay verified/
Wait@90s /❯ *$/
Sleep 5s
