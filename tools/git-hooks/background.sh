# Shared helper of the git hooks (#403), sourced by post-commit and pre-push; not a hook itself.
# run_detached <log> <command> [args...]: starts the command in the background so that the hook does not wait for it.
# Works with and without a terminal: nohup aborts without one («can't detach from console»), setsid is missing under
# macOS. Instead a subshell ignores SIGHUP (the command inherits that), reads nothing (stdin /dev/null), appends all
# output to the log and is removed from the job table of the hook (disown).
run_detached() {
  local log="$1"; shift
  mkdir -p "$(dirname "$log")"
  ( trap '' HUP; exec "$@" ) >>"$log" 2>&1 </dev/null &
  disown 2>/dev/null || true
}
