#!/usr/bin/env bash
# Prints the shared crate version ([workspace.package]) of the root Cargo.toml on stdin.
set -euo pipefail

version=$(awk -F'"' '/^\[/ { section = $0 } section == "[workspace.package]" && /^version *=/ { print $2 }')
if [[ ! $version =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
  echo "The [workspace.package] version must be MAJOR.MINOR.PATCH, found '$version'." >&2
  exit 1
fi
echo "$version"
