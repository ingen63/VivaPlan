#!/bin/sh
# AI review (#386): merge the reports of a run folder into the summary file.
# Usage: tools/ki-durchsicht/summary.sh local/ki-durchsicht/<date>
exec python3 "$(dirname "$0")/durchsicht.py" summary "$@"
