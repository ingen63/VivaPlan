"""#403: background start of the git hooks without a terminal. Run: python3 -m unittest tools/test_git_hooks.py

Makes a real commit (post-commit) and a real push (pre-push) in a throwaway repository that uses the hooks of this
project. The git process runs in a new session without a controlling terminal, stdin and stdout are no TTY (as in
Claude Code). A dummy script replaces the build (BUILD_INSTALL_SCRIPT) and the report fetch (FETCH_REPORT_SCRIPT); it
writes its PID and keeps running for a while, so the test can check that the background process is alive.
"""
import os
import platform
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HOOKS = ROOT / "tools" / "git-hooks"

DUMMY = """#!/usr/bin/env bash
echo "dummy: started $$"
echo $$ > "{pidfile}"
sleep 5
echo "dummy: done"
"""


def wait_for(path: Path, seconds: float = 5.0) -> bool:
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if path.exists() and path.read_text().strip():
            return True
        time.sleep(0.05)
    return False


def alive(pid: int) -> bool:
    try:
        os.kill(pid, 0)
        return True
    except OSError:
        return False


class GitHooksBackgroundTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.repo = base / "repo"
        self.remote = base / "remote.git"
        self.pidfile = base / "dummy.pid"
        self.dummy = base / "dummy.sh"
        self.dummy.write_text(DUMMY.format(pidfile=self.pidfile))
        self.dummy.chmod(0o755)
        self.env = dict(os.environ, BUILD_INSTALL_SCRIPT=str(self.dummy), FETCH_REPORT_SCRIPT=str(self.dummy))
        self.env.pop("BUILD_INSTALL", None)
        self.env.pop("FETCH_REPORT", None)
        self.git("init", "-q", "-b", "main", str(self.repo), cwd=base)
        self.git("init", "-q", "--bare", str(self.remote), cwd=base)
        self.git("config", "core.hooksPath", str(HOOKS))
        self.git("remote", "add", "origin", str(self.remote))

    def tearDown(self):
        if self.pidfile.exists() and self.pidfile.read_text().strip():
            pid = int(self.pidfile.read_text())
            if alive(pid):
                os.kill(pid, 15)
        self.tmp.cleanup()

    def git(self, *args, cwd=None):
        """Runs git without a controlling terminal (new session), stdin and stdout no TTY; returns seconds."""
        start = time.monotonic()
        subprocess.run(
            ["git", "-c", "user.name=Test", "-c", "user.email=test@example.invalid", "-c", "commit.gpgsign=false",
             *args],
            cwd=cwd or self.repo, env=self.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT, start_new_session=True, check=True,
        )
        return time.monotonic() - start

    def commit(self, path: str, text: str) -> float:
        file = self.repo / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text)
        self.git("add", path)
        return self.git("commit", "-q", "-m", f"change {path}")

    def assert_started(self, log: Path):
        self.assertTrue(wait_for(self.pidfile), f"dummy did not start; log: {log.read_text() if log.exists() else '-'}")
        self.assertTrue(alive(int(self.pidfile.read_text())), "background process is not running")
        text = log.read_text()
        self.assertIn("dummy: started", text)
        self.assertNotIn("nohup", text)

    def test_issue_403_ak1_ak2_ak4_post_commit_starts_build_without_terminal(self):
        seconds = self.commit("crates/app/src/x.rs", "// x\n")
        self.assertLess(seconds, 2.0, "the commit waits for the build")
        if platform.system() != "Darwin":  # post-commit builds only under macOS: nothing may start elsewhere
            self.assertFalse(wait_for(self.pidfile, 1.0), "post-commit started a build outside macOS")
            return
        self.assert_started(self.repo / "target" / "build-install.log")

    def test_issue_403_ak3_ak4_pre_push_starts_report_without_terminal(self):
        self.env["BUILD_INSTALL"] = "0"
        self.commit("Cargo.toml", "[workspace]\n")
        self.git("push", "-q", "--no-verify", "origin", "main")  # first push: no hook (would start the test agent)
        self.commit("README.md", "x\n")  # no Rust change: the hook ends early and starts the report
        seconds = self.git("push", "-q", "origin", "main")
        self.assertLess(seconds, 2.0, "the push waits for the report")
        self.assert_started(self.repo / "local" / "test-quality" / "fetch-report.log")


if __name__ == "__main__":
    unittest.main()
