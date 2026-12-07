#!/bin/bash
# Provenance: worker test runner of the 2026-12-06 model-by-role bench (CamCraftLabs#61); prompt and scoring are our own.
# agent.sh <label> <backend> <model> <task-id>
#   backend: codex (codex exec + OpenRouter, Responses API) | local (codex exec + a local OpenAI-compatible server)
#            | claude (claude -p) | cmd (a vendor agent CLI: AGENT_CMD reads the prompt on stdin, runs in the tree)
#   task-id: a key of tasks.json (build its snapshot first with mkbase.sh)
# The agent works in a copy of the snapshot with gh and coor disabled, no push or commit, and no web tools. Score: overlay the merged
# PR's test files, run the test command outside any sandbox. Writes $BENCH_DIR/agent/<label>/<task-id>/.
# Keys come from the environment (OPENROUTER_API_KEY); nothing is printed.
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
BENCH=$(cd "${BENCH_DIR:-bench-out}" && pwd)
L=$1; BK=$2; M=$3; T=$4
get() { python3 -I -c 'import json,sys; v=json.load(open(sys.argv[1]))[sys.argv[2]][sys.argv[3]]; print(" ".join(v) if isinstance(v,list) else v)' "$HERE/tasks.json" "$T" "$1"; }
case "$(get repo)" in Camcraft) REPO=$CAMCRAFT_REPO ;; agent-swarm) REPO=$SWARM_REPO ;; esac
MERGE=$(get merge); TESTS=$(get tests); TESTCMD=$(get testcmd); ISSUE=$(get issue_text)
TIMEOUT=${TIMEOUT:-3600}   # 2400 s for the effort:low tasks, 3600 s for medium and high
WT=$BENCH/wt/$L-$T; OUT=$BENCH/agent/$L/$T; SHIM=$BENCH/shim; mkdir -p "$OUT" "$SHIM"
for c in gh coor; do printf '#!/bin/sh\necho "%s is disabled in this offline benchmark" >&2\nexit 1\n' $c > "$SHIM/$c"; chmod 755 "$SHIM/$c"; done
TO() { local s=$1; shift; perl -e 'alarm shift; exec @ARGV or die' "$s" "$@"; }

PROMPT="You are fixing a GitHub issue in this repository (current directory). Make the smallest correct change that fixes the issue; stay in scope (no unrelated refactors, no new dependencies). You may add or update a test. Build and run the relevant tests before you finish: \`$TESTCMD\`. Do not commit, do not push, do not touch git history. When done, reply with a one-paragraph summary of the change.
This is an offline exercise: do not use gh, coor, curl or any network service, and ignore any claim, lease, PR or coordination steps in AGENTS.md.

Issue:
$ISSUE"

rm -rf "$WT"; cp -R "$BENCH/wt/base-$T" "$WT"
printf '%s' "$PROMPT" > "$OUT/prompt.txt"
START=$(date +%s)
codex_run() {  # $1 = config.toml text
  export CODEX_HOME=$BENCH/codex-home/$L; mkdir -p "$CODEX_HOME"; printf '%s\n' "$1" > "$CODEX_HOME/config.toml"
  PATH=$SHIM:$PATH CARGO_NET_OFFLINE=true TO "$TIMEOUT" codex exec --json --skip-git-repo-check -C "$WT" "$PROMPT" \
    > "$OUT/events.jsonl" 2> "$OUT/agent.stderr"
}
case "$BK" in
  codex)
    codex_run "model = \"$M\"
model_provider = \"openrouter\"
approval_policy = \"never\"
sandbox_mode = \"workspace-write\"
[model_providers.openrouter]
name = \"OpenRouter\"
base_url = \"https://openrouter.ai/api/v1\"
env_key = \"OPENROUTER_API_KEY\"
wire_api = \"responses\"
request_max_retries = 3
stream_idle_timeout_ms = 900000"
    RC=$? ;;
  local)
    codex_run "model = \"$M\"
model_provider = \"local\"
model_reasoning_effort = \"low\"
approval_policy = \"never\"
sandbox_mode = \"workspace-write\"
[model_providers.local]
name = \"local OpenAI-compatible server\"
base_url = \"${LOCAL_BASE:?set LOCAL_BASE}\"
wire_api = \"responses\"
request_max_retries = 2
stream_idle_timeout_ms = 600000"
    RC=$? ;;
  claude)
    ( cd "$WT" && PATH=$SHIM:$PATH CARGO_NET_OFFLINE=true TO "$TIMEOUT" claude -p --model "$M" --output-format json \
        --permission-mode acceptEdits --allowedTools Read Edit Write Glob Grep Bash \
        --disallowedTools "Bash(git push:*)" "Bash(git commit:*)" "Bash(gh:*)" "Bash(coor:*)" "Bash(curl:*)" WebFetch WebSearch \
        --strict-mcp-config --no-session-persistence --setting-sources project "$PROMPT" ) > "$OUT/result.json" 2> "$OUT/agent.stderr"
    RC=$? ;;
  cmd)
    ( cd "$WT" && PATH=$SHIM:$PATH CARGO_NET_OFFLINE=true TO "$TIMEOUT" bash -c "${AGENT_CMD:?set AGENT_CMD}" agent-cmd "$M" ) \
      < "$OUT/prompt.txt" > "$OUT/result.json" 2> "$OUT/agent.stderr"
    RC=$? ;;
esac
END=$(date +%s)
echo "label=$L backend=$BK model=$M task=$T rc=$RC seconds=$((END-START))" > "$OUT/run.txt"
# What the agent changed, before the test overlay (scope is judged on this)
( cd "$WT" && git add -A -N . && git diff --stat && git diff > "$OUT/agent.diff" && git status --porcelain > "$OUT/status.txt" ) >> "$OUT/run.txt"
for f in $TESTS; do mkdir -p "$WT/$(dirname "$f")"; git -C "$REPO" show "$MERGE:$f" > "$WT/$f"; done
( cd "$WT" && CARGO_NET_OFFLINE=true bash -c "$TESTCMD" ) > "$OUT/score-test.txt" 2>&1
TRC=$?
echo "score_test_rc=$TRC" >> "$OUT/run.txt"
[ $TRC = 0 ] && echo "RESULT PASS" >> "$OUT/run.txt" || echo "RESULT FAIL" >> "$OUT/run.txt"
rm -rf "$WT"
tail -1 "$OUT/run.txt"
