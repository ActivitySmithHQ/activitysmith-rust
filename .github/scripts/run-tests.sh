#!/usr/bin/env bash
# Runs the tests.
#
# After an API change, sdk-tooling opens a pull request that changes only `tests/spec/`. The SDK
# cannot have the new operations and fields yet, so for that pull request a contract mismatch is a
# warning. When the pull request changes anything else, and on main, a mismatch fails.
set -euo pipefail

contract_only=false
if [[ "${GITHUB_EVENT_NAME:-}" == "pull_request" ]]; then
  # HEAD is the merge commit of the pull request, so its first parent is the base branch.
  changed="$(git diff --name-only HEAD^1 HEAD)"
  if [[ -n "$changed" ]] && ! grep -qv '^tests/spec/' <<<"$changed"; then
    contract_only=true
  fi
fi

if [[ "$contract_only" == false ]]; then
  exec cargo test --workspace --locked
fi

# Everything except the contract is the same as on main. A build error still fails here.
cargo test --locked --test contract --no-run
if output="$(cargo test --locked --test contract -- --color never 2>&1)"; then
  echo "$output"
  echo "The SDK already matches the new contract."
  exit 0
fi

echo "$output"
echo "::warning title=The SDK does not match the new contract::Add what this run lists as missing to this branch before you merge. CI on main fails without it."
{
  echo "### The SDK does not match the new contract"
  echo
  echo "Add what is missing to this branch before you merge. CI on \`main\` fails without it."
  echo
  echo '```text'
  echo "$output"
  echo '```'
} >>"${GITHUB_STEP_SUMMARY:-/dev/null}"
