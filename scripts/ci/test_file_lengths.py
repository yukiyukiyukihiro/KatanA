"""作業中、コミット、マージ後で実際に公開する版を判定する。"""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "check_file_length.py"


class ImplementationLines(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.repo = Path(scratch.name)
        local = subprocess.check_output(["git", "rev-parse", "--local-env-vars"], text=True)
        self.env = {k: v for k, v in os.environ.items() if k not in local.splitlines()}
        self.git("init", "-q")
        self.git("config", "user.name", "Fixture")
        self.git("config", "user.email", "test@example.invalid")
        self.git("config", "commit.gpgSign", "false")
        self.git("commit", "--allow-empty", "-qm", "base")

    def git(self, *args):
        return subprocess.check_output(["git", *args], env=self.env, cwd=self.repo, text=True)

    def check(self, mode, *failed):
        result = subprocess.run([sys.executable, "-B", str(SCRIPT), mode], env=self.env,
                                cwd=self.repo, capture_output=True, text=True)
        self.assertEqual(result.returncode, int(bool(failed)), result.stderr)
        self.assertCountEqual(result.stderr.splitlines(), [f"{name}: 201 > 200" for name in failed])

    def write_lines(self, names, count):
        for name in names:
            (self.repo / name).write_bytes(b"line\n" * (count - 1) + b"last")

    def test_untracked_and_final_line_without_newline(self):
        names = ("Dockerfile", "ui.Dockerfile", "Dockerfile.test", "tools.just", "setup.ps1",
                 "view.m", "shader.wgsl", "main.wxs", "test.py", "logic.rs", "space name.sh")
        self.write_lines(names, 200)
        self.check("--all")
        self.write_lines(names, 201)
        self.check("--worktree", *names)
        self.check("--all", *names)
        self.check("--staged")

    def test_backup_suffix_does_not_hide_implementation(self):
        names = ("mod.rs.bak", "app.py.OLD", "view.ts.orig~", "Dockerfile.backup", "hook.sh.bak.tmp")
        self.write_lines((*names, "notes.md.bak", "Cargo.toml.orig"), 201)
        self.check("--all", *names)
        self.check("--worktree", *names)
        self.git("add", "--", *names)
        self.check("--staged", *names)
        self.git("commit", "-qm", "backup")
        self.check("HEAD^", *names)

    def check_git_processes(self, mode, *failed):
        trace = self.repo / "git-trace.json"
        trace.write_bytes(b"")
        self.env["GIT_TRACE2_EVENT"] = str(trace)
        try:
            self.check(mode, *failed)
        finally:
            del self.env["GIT_TRACE2_EVENT"]
        names = [e["name"] for e in map(json.loads, trace.read_bytes().splitlines())
                 if e["event"] == "cmd_name"]
        self.assertEqual(names.count("cat-file"), 1, names)

    def test_selects_changed_objects_once_and_ignores_deleted_files(self):
        names = ("one.rs", "two paths.py", "old.sh")
        self.write_lines(names, 200)
        self.git("add", "--", *names)
        self.git("commit", "-qm", "baseline")
        self.git("mv", "old.sh", "dest.sh")
        self.git("rm", "-q", "one.rs")
        self.write_lines(("two paths.py",), 201)
        (self.repo / "binary.rs").write_bytes(b"zero\0byte\n" * 200)
        self.git("add", "--", "two paths.py", "binary.rs")
        self.write_lines(("two paths.py", "dest.sh"), 1)
        self.check_git_processes("--staged", "two paths.py")
        self.git("commit", "-qm", "changed")
        self.check_git_processes("HEAD^", "two paths.py")
        self.check_git_processes("0" * 40, "two paths.py")

    def test_path_separators_do_not_split_object_requests(self):
        filename = "part next.rs" if os.name == "nt" else "part\nnext.rs"
        self.write_lines((filename, "normal.py"), 201)
        self.git("add", "--", filename, "normal.py")
        result = subprocess.run([sys.executable, "-B", str(SCRIPT), "--staged"], env=self.env,
                                cwd=self.repo, capture_output=True, text=True)
        self.assertEqual(result.returncode, 1)
        self.assertIn(f"{filename}: 201 > 200\n", result.stderr)
        self.assertIn("normal.py: 201 > 200\n", result.stderr)

    def test_missing_git_object_never_passes_as_an_empty_file(self):
        # オブジェクトは保存せず、欠けたインデックス参照を実際の Git で再現する。
        path = self.repo / "missing.rs"
        path.write_text("absent object", encoding="utf-8")
        oid = self.git("hash-object", "missing.rs").strip()
        self.git("update-index", "--add", "--cacheinfo", f"100644,{oid},missing.rs")
        result = subprocess.run([sys.executable, "-B", str(SCRIPT), "--staged"], env=self.env,
                                cwd=self.repo, capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(oid, result.stderr)

    def test_index_and_committed_bytes_are_distinct_from_local_edits(self):
        names = ("source.rs",)
        self.write_lines(names, 201)
        self.git("add", "--", *names)
        self.write_lines(names, 200)
        self.check("--staged", *names)
        self.check("--worktree")
        self.git("commit", "-qm", "over limit")
        self.check("HEAD^", *names)
        self.git("add", "--", *names)
        (self.repo / names[0]).write_bytes(b"changed\n" * 201)
        self.check("--worktree", *names)
        self.check("--staged")


if __name__ == "__main__":
    unittest.main()
