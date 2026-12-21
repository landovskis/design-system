#!/usr/bin/env bash
# Fails unless the shared crate version is higher than the one at a base commit.
# Usage: scripts/check-version-bump.sh <base-ref>
set -euo pipefail
cd "$(dirname "$0")/.."

base_ref=${1:?usage: check-version-bump.sh <base-ref>}

fail() {
  echo "${GITHUB_ACTIONS:+::error::}$*" >&2
  exit 1
}

base_toml=$(git show "$base_ref:Cargo.toml") || fail "Cannot read Cargo.toml at $base_ref."
base=$(scripts/crate-version.sh <<<"$base_toml")
head=$(scripts/crate-version.sh <Cargo.toml)

# One version for every crate: a crate that sets its own would not match the tag.
for manifest in crates/*/Cargo.toml; do
  grep -qx 'version.workspace = true' "$manifest" ||
    fail "$manifest must use 'version.workspace = true'."
done

IFS=. read -r base_major base_minor base_patch <<<"$base"
IFS=. read -r major minor patch <<<"$head"
if ((major != base_major)); then
  higher=$((major > base_major))
elif ((minor != base_minor)); then
  higher=$((minor > base_minor))
else
  higher=$((patch > base_patch))
fi

((higher)) || fail "The version is $head and the base branch has $base. Raise it in Cargo.toml ([workspace.package]), then run 'cargo update --workspace'. See crates/README.md."
echo "Version goes from $base to $head."
