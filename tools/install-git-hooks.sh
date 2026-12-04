#!/usr/bin/env bash
# npm prepare installs a dispatcher without changing Git configuration or custom hooks.
set -euo pipefail

case "${CI:-}" in true|TRUE|1) exit 0 ;; esac
command -v git >/dev/null 2>&1 || exit 0
script_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
repository_root=$(git -C "$script_root" rev-parse --show-toplevel 2>/dev/null) || exit 0
[ "$(cd "$repository_root" && pwd -P)" = "$script_root" ] || exit 0
if git -C "$repository_root" config --get core.hooksPath >/dev/null; then
  printf '%s\n' 'Through the Days: existing core.hooksPath is unchanged; run npm run verify:ui before pushing.'
  exit 0
fi

# Keep the lexical hooks path: --git-path canonicalizes an existing hooks
# symlink, which would hide it before the preservation check below.
common_dir=$(git -C "$repository_root" rev-parse --git-common-dir)
case "$common_dir" in /*) ;; *) common_dir="$repository_root/$common_dir" ;; esac
hook_dir="$common_dir/hooks"
hook="$hook_dir/pre-push"
if [ -L "$hook" ] || [ -L "$hook_dir" ]; then
  printf '%s\n' 'Through the Days: existing hook symlink is unchanged; run npm run verify:ui before pushing.'
  exit 0
fi
mkdir -p "$hook_dir"
temporary=$(mktemp "$hook_dir/.ttd-pre-push.XXXXXX")
trap 'rm -f "$temporary"' EXIT
cat > "$temporary" <<'HOOK'
#!/usr/bin/env bash
# Through the Days managed pre-push dispatcher v2.
set -eu
repository_root=$(git rev-parse --show-toplevel)
validator="$repository_root/.githooks/pre-push"
committed_validator=$(git -C "$repository_root" ls-tree HEAD -- .githooks/pre-push)
if [ -z "$committed_validator" ]; then
  printf '%s\n' 'Through the Days pre-push: this checkout has no versioned validator (for example an older branch); no UI checks were run.' >&2
  exit 0
fi
if [ ! -f "$validator" ] || [ ! -s "$validator" ] || [ -L "$validator" ] ||
   ! git -C "$repository_root" diff --quiet HEAD -- .githooks/pre-push; then
  printf '%s\n' 'Through the Days pre-push: the committed validator is missing, empty, symbolic or modified. Restore or commit a valid validator before pushing.' >&2
  exit 1
fi
exec bash "$validator" "$@"
HOOK
chmod 755 "$temporary"
if [ -e "$hook" ]; then
  if [ -f "$hook" ] && cmp -s "$temporary" "$hook"; then
    chmod 755 "$hook"
  else
    printf '%s\n' 'Through the Days: existing custom pre-push hook is unchanged; run npm run verify:ui before pushing.'
  fi
elif ln "$temporary" "$hook" 2>/dev/null; then
  printf '%s\n' 'Through the Days: installed the pre-push UI validator.'
elif [ -e "$hook" ] || [ -L "$hook" ]; then
  printf '%s\n' 'Through the Days: a pre-push hook appeared during installation and was left unchanged; run npm run verify:ui before pushing.'
else
  printf '%s\n' 'Through the Days: the pre-push hook could not be installed. Run npm run verify:ui before pushing, then retry bash tools/install-git-hooks.sh.' >&2
  exit 1
fi
