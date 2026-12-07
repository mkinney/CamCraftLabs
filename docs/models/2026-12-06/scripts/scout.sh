#!/bin/bash
# Provenance: context-scout test runner of the 2026-12-06 model-by-role bench (CamCraftLabs#61); our own script.
# scout.sh <label> <backend> <model> <set>   set: easy | hard  (questions in scout-questions-<set>.md)
#   backend: codex (codex exec + OpenRouter, read-only sandbox) | claude (claude -p, read/search tools only)
#            | cmd (a vendor agent CLI: AGENT_CMD reads the prompt on stdin, runs in the snapshot)
# The snapshot is CamCraft f9f7c6a1d made with `mkbase.sh`-style git archive into $BENCH_DIR/wt/base-camcraft-head
# (see method.md). Writes $BENCH_DIR/scout-<set>/<label>/{answer.md,run.txt}. Time limit 1800 s.
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
BENCH=$(cd "${BENCH_DIR:-bench-out}" && pwd)
L=$1; BK=$2; M=$3; SET=$4
SNAP=$BENCH/wt/base-camcraft-head; OUT=$BENCH/scout-$SET/$L; Q=$HERE/scout-questions-$SET.md; SHIM=$BENCH/shim
mkdir -p "$OUT" "$SHIM"
for c in gh coor; do printf '#!/bin/sh\necho "%s is disabled in this offline benchmark" >&2\nexit 1\n' $c > "$SHIM/$c"; chmod 755 "$SHIM/$c"; done
TO() { local s=$1; shift; perl -e 'alarm shift; exec @ARGV or die' "$s" "$@"; }
START=$(date +%s)
case "$BK" in
  codex)
    export CODEX_HOME=$BENCH/codex-home/scout-$L; mkdir -p "$CODEX_HOME"
    cat > "$CODEX_HOME/config.toml" <<EOF
model = "$M"
model_provider = "openrouter"
approval_policy = "never"
sandbox_mode = "read-only"
[model_providers.openrouter]
name = "OpenRouter"
base_url = "https://openrouter.ai/api/v1"
env_key = "OPENROUTER_API_KEY"
wire_api = "responses"
request_max_retries = 3
stream_idle_timeout_ms = 900000
EOF
    PATH=$SHIM:$PATH TO 1800 codex exec --json --skip-git-repo-check -C "$SNAP" -o "$OUT/answer.md" "$(cat "$Q")" \
      > "$OUT/events.jsonl" 2> "$OUT/agent.stderr"
    RC=$? ;;
  claude)
    ( cd "$SNAP" && PATH=$SHIM:$PATH TO 1800 claude -p --model "$M" --output-format json \
        --allowedTools Read Glob Grep "Bash(rg:*)" "Bash(grep:*)" "Bash(sed -n:*)" "Bash(ls:*)" "Bash(wc:*)" \
        --disallowedTools Edit Write WebFetch WebSearch --strict-mcp-config --no-session-persistence \
        --setting-sources project "$(cat "$Q")" ) > "$OUT/result.json" 2> "$OUT/agent.stderr"
    RC=$?
    python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1])).get("result",""))' "$OUT/result.json" > "$OUT/answer.md" ;;
  cmd)
    ( cd "$SNAP" && PATH=$SHIM:$PATH TO 1800 bash -c "${AGENT_CMD:?set AGENT_CMD}" agent-cmd "$M" ) < "$Q" \
      > "$OUT/result.json" 2> "$OUT/agent.stderr"
    RC=$?
    python3 -I -c 'import json,sys
d=json.load(open(sys.argv[1])); print(d.get("result") or d.get("response") or d.get("text") or "")' "$OUT/result.json" > "$OUT/answer.md" ;;
esac
END=$(date +%s)
echo "label=$L backend=$BK model=$M rc=$RC seconds=$((END-START))" > "$OUT/run.txt"
git -C "$SNAP" status --porcelain | head -5 >> "$OUT/run.txt"   # read-only check: must add nothing
cat "$OUT/run.txt"
