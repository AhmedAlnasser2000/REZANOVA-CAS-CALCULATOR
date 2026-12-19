#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Copyright (c) 2026 Ahmed Faisal Alnasser

# TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4.7): checks our GitHub workflows for
# unsafe patterns with zizmor, installed into a throwaway environment from the hash-pinned
# tools/zizmor-requirements.txt (pip refuses a file whose hash differs).
#
#   bash tools/run-zizmor.sh            offline: only our own files are read (every pull request)
#   bash tools/run-zizmor.sh --online   also asks GitHub about the actions we pin (the weekly audit; needs GH_TOKEN)
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
env_dir="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/rezanova-zizmor"
mode="--offline"
if [ "${1:-}" = "--online" ]; then mode=""; fi

if [ ! -x "$env_dir/bin/zizmor" ]; then
  python3 -m venv "$env_dir"
  "$env_dir/bin/pip" install --quiet --disable-pip-version-check --require-hashes --no-deps --only-binary :all: \
    -r "$root/tools/zizmor-requirements.txt"
fi

# shellcheck disable=SC2086
exec "$env_dir/bin/zizmor" $mode --config "$root/.github/zizmor.yml" "$root/.github/workflows"
