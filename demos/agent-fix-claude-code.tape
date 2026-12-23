# Recorded replay, no model. Put the candidate's `offing` on PATH, then: vhs demos/agent-fix-claude-code.tape
Output docs/assets/agent-fix-loop/claude-code.gif

Require offing
Require node

Set Shell "bash"
Set FontSize 16
Set Width 1300
Set Height 760
Set Padding 24
Set Framerate 10
Set TypingSpeed 20ms
Set CursorBlink false

Type "bash demos/agent-fix-loop.sh claude-code" Enter
Wait+Screen@60s /agent-fix-loop: ok/
Sleep 6s
