#!/usr/bin/env bash
# Replays one recorded hook payload for a host against the `offing` on PATH: no model, no key.
# Usage: bash demos/agent-fix-loop.sh claude-code|codex|cursor
set -euo pipefail

host="${1:?usage: agent-fix-loop.sh claude-code|codex|cursor}"
project="$(mktemp -d)"
trap 'rm -rf "$project"' EXIT
cd "$project"

manifest() { printf '{\n  "name": "demo",\n  "private": true,\n  "dependencies": {%s}\n}' "$1"; }

payload() {
  CONTENT="$1" HOST="$host" node -e '
    const { CONTENT: content, HOST: host } = process.env;
    const cwd = process.cwd();
    const patch = ["*** Begin Patch", "*** Add File: package.json", ...content.split("\n").map((l) => "+" + l), "*** End Patch"];
    console.log(JSON.stringify(host === "codex"
      ? { cwd, hook_event_name: "PreToolUse", tool_name: "apply_patch", tool_input: { command: patch.join("\n") } }
      : { cwd, hook_event_name: host === "cursor" ? "preToolUse" : "PostToolUse", tool_name: "Write",
          tool_input: { file_path: cwd + "/package.json", content } }));'
}

# Claude Code reports after the write; Codex and Cursor ask before it.
guard() {
  if [ "$host" = claude-code ]; then printf '%s' "$1" >package.json; fi
  payload "$1" | offing hook "$host" 2>&1 || true
}

# The tapes export the recording colors; a plain run stays plain.
paint() { if declare -F _offing_color >/dev/null; then _offing_color; else cat; fi; }

echo "Recorded replay of the $host hook payload. No model is running."
echo
echo "Session 1: the agent writes package.json with jade."
answer="$(guard "$(manifest '"jade": "^1.11.0"')")"
# Cursor answers in JSON; show the message it hands the agent.
if [ "$host" = cursor ]; then answer="$(node -e 'console.log(JSON.parse(process.argv[1]).agent_message)' "$answer")"; fi
printf '%s\n\n' "$answer" | paint
sleep 4

command="$(printf '%s\n' "$answer" | sed -n 's/^ *Run: //p')"
[ -n "$command" ] || { echo "The hook returned no command." >&2; exit 1; }
[ -f package.json ] || manifest '' >package.json
echo "The agent runs: $command"
npm_config_ignore_scripts=true npm_config_audit=false npm_config_fund=false bash -c "$command"
echo
sleep 2

echo "Session 2: the same hook on the fixed package.json."
again="$(guard "$(cat package.json)")"
[ -z "$again" ] || { printf '%s\n' "$again"; echo "The finding came back." >&2; exit 1; }
offing scan . --no-cache >scan.txt 2>&1 || true
if grep -qi jade scan.txt; then cat scan.txt; exit 1; fi
echo "No finding. agent-fix-loop: ok"
