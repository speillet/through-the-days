#!/usr/bin/env bash
# Native smoke check of the debug app bundle on macOS, using a throwaway data folder.
#
#   1. write.js   — record Morning mood/energy, write a synthetic entry, Command-S, quit.
#   2. recover.js — relaunch: the exact text and scores come back from the SQLite journal.
#   3. recover.js — relaunch with French as the system language: the interface stays English.
#   4. reading.js — Calendar/Book/report queries, weekly notes and a private milestone.
#   5. reading-recover.js — relaunch: authored reading records return from native SQLite.
#
# Build the bundle first:
#   npm run tauri --workspace @through-the-days/desktop -- build --debug --bundles app
# The real application data folder and Keychain are never used (TTD_DATA_DIR is honoured by
# debug builds only). Each launch briefly shows the application window.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../../.." && pwd)"
app="$repo/target/debug/bundle/macos/Through the Days.app/Contents/MacOS/through-the-days"
if [ ! -x "$app" ]; then
  echo "Debug bundle not found. Build it with: npm run tauri --workspace @through-the-days/desktop -- build --debug --bundles app" >&2
  exit 1
fi

data="$(mktemp -d "${TMPDIR:-/tmp}/ttd-native-smoke.XXXXXX")"
trap 'rm -rf "$data"' EXIT

failures=0
launch() {
  local label="$1" script="$2"
  shift 2
  local output status
  set +e
  output="$(TTD_DATA_DIR="$data" TTD_SMOKE_SCRIPT="$here/$script" "$app" "$@" 2>&1)"
  status=$?
  set -e
  echo "== $label (exit $status)"
  printf '%s\n' "$output" | grep '^TTD_SMOKE_REPORT ' || printf '%s\n' "$output" | tail -n 20
  if [ "$status" -ne 0 ]; then failures=$((failures + 1)); fi
}

launch "write and save" write.js
launch "relaunch and recover" recover.js
launch "relaunch with French system language" recover.js -AppleLanguages "(fr-FR)" -AppleLocale fr_FR
launch "native reading and authored records" reading.js
launch "relaunch and recover authored reading records" reading-recover.js
launch "native CBT worksheet and action plan" cbt.js
launch "relaunch and recover CBT records" cbt.js
launch "native CBT weekly review and timeline" cbt-reviews.js
launch "native flexible practice" practice.js
launch "relaunch and recover flexible practice" practice.js

# ACT uses another disposable journal, deterministic provider replies and in-memory
# secret stores. The registered backup folder is outside that journal's data folder.
act_data="$data/act-journal"
act_backups="$data/act-backups"
mkdir -p "$act_data" "$act_backups"
python3 - "$act_data" "$act_backups" <<'PY'
import json
from pathlib import Path
import sys
Path(sys.argv[1], "backup-plan.json").write_text(json.dumps({"folder": sys.argv[2], "remember": False}))
PY

launch_act() {
  local label="$1" script="$2"
  local output status
  set +e
  output="$(TTD_DATA_DIR="$act_data" TTD_SMOKE_SCRIPT="$here/$script" TTD_SMOKE_ACT_FIXTURE=1 "$app" 2>&1)"
  status=$?
  set -e
  echo "== $label (exit $status)"
  printf '%s\n' "$output" | grep '^TTD_SMOKE_REPORT ' || printf '%s\n' "$output" | tail -n 20
  if [ "$status" -ne 0 ]; then failures=$((failures + 1)); fi
}

launch_act "native journal-led ACT with deterministic analysis" act-analysis.js
launch_act "relaunch and continue ACT without a provider" act-recover.js
launch_act "native manual ACT and encrypted recovery" act.js
launch_act "relaunch after encrypted ACT recovery" act-recover.js

act_data="$data/cbt-library-journal"
mkdir -p "$act_data" "$data/cbt-library-backups"
python3 - "$act_data" "$data/cbt-library-backups" <<'PY'
import json
from pathlib import Path
import sys
Path(sys.argv[1], "backup-plan.json").write_text(json.dumps({"folder": sys.argv[2], "remember": False}))
PY
launch_act "native extended CBT library and encrypted recovery" cbt-library.js
launch_act "relaunch extended CBT records and dated attempts" cbt-library-recover.js

# Semantic IPC shares the same guarded in-memory provider, in its own empty journal.
act_data="$data/semantic-journal"
mkdir -p "$act_data"
launch_act "native semantic consent, review and source invalidation" semantic.js

act_data="$data/correction-journal"
mkdir -p "$act_data"
launch_act "native OpenAI and OpenRouter corrections on three fields" corrections.js

# Local memories use another disposable journal, with the guarded in-memory secret
# stores; these scenarios never connect a provider or make an AI request.
act_data="$data/memory-journal"
mkdir -p "$act_data"
launch_act "native local memory search, explicit pins and deletion" memories.js
launch_act "relaunch memory recovery and source revocation" memories-recover.js

# Questions share the guarded synthetic transport in a separate disposable journal.
act_data="$data/question-journal"
mkdir -p "$act_data"
launch_act "native question consent, explicit retention and feedback" questions.js
launch_act "relaunch saved question and revoke source" questions-recover.js

# Personal Patterns is a read-only local surface, with no connected provider.
act_data="$data/pattern-journal"
mkdir -p "$act_data"
launch_act "native local comparisons and permission recheck" patterns.js

# Reviewed-topic recall uses saved synthetic history, then disconnects before reading.
act_data="$data/topic-recall-journal"
mkdir -p "$act_data"
launch_act "native local reviewed-topic retrieval without a connected provider" topic-recall.js

if [ -f "$data/journal.sqlite" ]; then
  echo "== journal folder: $(ls "$data" | tr '\n' ' ')"
fi
if [ "$failures" -ne 0 ]; then
  echo "Native smoke check failed ($failures scenario(s))." >&2
  exit 1
fi
echo "Native smoke check passed."
