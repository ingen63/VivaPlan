#!/bin/sh
# AI review (#386): one headless session (claude -p) per persona, reaching only vivaplan mcp --read-only.
# Usage: tools/ki-durchsicht/run.sh [-j N] [--modell sonnet] [--budget 2] [--trocken] [<persona>...]
# Reports go to local/ki-durchsicht/<date>/, costs and duration next to them. Details: README.md
exec python3 "$(dirname "$0")/durchsicht.py" run "$@"
