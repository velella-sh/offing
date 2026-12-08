# Record with OFFING_VERSION set and bash demos/build.sh --record forecast.
Output docs/demos/forecast.gif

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
Env NO_COLOR "1"

Hide
Type@1ms 'source demos/colorize.sh && offing_demo_setup && clear' Enter
Wait@10s /❯ *$/
Show
Sleep 1s

Type "npx @velella/offing forecast . --as-of 2026-07-01 --data-version bundled" Enter
Wait+Screen@10s /(?m)^Forecast from 2026-07-01 to 2027-07-01 /
Wait+Screen@10s /github-actions\.checkout\.node20/
Wait+Screen@10s /\.github\/workflows\/ci\.yml:9/
Wait@10s /❯ *$/
Sleep 10s
Hide
Type@1ms '[[ $? == 0 ]] && echo "forecast-demo: ok"' Enter
Wait+Screen@10s /(?m)^forecast-demo: ok *$/

# Caption 00:00:00,000 --> 00:00:03,100
# | npx @velella/offing forecast . --as-of 2026-07-01
# | --data-version bundled

# Caption 00:00:03,100 --> 00:00:07,000
# | Weather: storm
# | Forecast from 2026-07-01 to 2027-07-01 (12 months)

# Caption 00:00:07,000 --> 00:00:13,500
# | 0-3 months · 3-6 months · 6-12 months
