"""公開・申請から独立したフォーク同期の入力境界と結果を検査する。"""

import json
import os
from pathlib import Path
import re
import subprocess
import sys
import unittest

from registry_sync_fixture import RegistrySyncFixture, SECRET
from winget_read_fixture import SOURCE, TARGET

SCRIPT = Path(__file__).resolve().with_name("sync_winget_fork.py")
WORKFLOW = SCRIPT.parents[2] / ".github/workflows/winget-fork-sync.yml"


class SyncOnlyTest(RegistrySyncFixture):
    def invoke(self, mode, *, success=False, token=SECRET):
        env = dict(os.environ, PATH=str(self.bin) + os.pathsep + os.environ["PATH"],
                   WINGET_GH_TOKEN=token, RUNNER_TEMP=str(self.root), KOMAC_MODE=mode,
                   FORK_LOG=str(self.fork_log), KOMAC_LOG=str(self.command_log))
        proc = subprocess.run([sys.executable, "-B", str(SCRIPT)], cwd=self.project,
                              capture_output=True, text=True, env=env)
        self.assertEqual(proc.returncode, 0 if success else 1, proc.stderr)
        report = (self.root / "winget-fork-sync.json").read_text()
        self.assertNotIn(SECRET, proc.stdout + proc.stderr + report)
        self.assertFalse(self.command_log.exists())
        self.assertEqual(proc.stderr, "")
        self.assertEqual(proc.stdout, report)
        return json.loads(report)

    def test_fast_forward_rechecked_against_both_refs(self):
        report = self.invoke("behind", success=True)
        self.assertEqual(json.loads(self.fork_log.read_text()), {"force": False, "sha": SOURCE})
        self.assertEqual(report, {"status": "behind", "result": "verified",
                                  "before": TARGET, "target": SOURCE, "behind": 117, "ahead": 0,
                                  "receipt": SOURCE, "fork_after": SOURCE, "upstream_after": SOURCE})

    def test_current_is_not_reported_as_an_update(self):
        self.assertEqual(self.invoke("success", success=True), {
            "status": "synchronized", "result": "not_needed", "target": SOURCE, "before": SOURCE})
        self.assertFalse(self.fork_log.exists())

    def test_no_write_when_unsafe_or_missing_credential(self):
        for mode in ("ahead", "diverged", "unknown-fork", "behind"):
            with self.subTest(mode=mode):
                report = self.invoke(mode, token="" if mode == "behind" else SECRET)
                self.assertEqual(report["result"], "blocked")
                self.assertFalse(self.fork_log.exists())

    def test_rejection_records_only_numeric_diagnostics(self):
        report = self.invoke("denied")
        self.assertEqual(report["result"], "failed")
        self.assertEqual((report["exit_code"], report["http_status"]), (1, 403))
        self.assertNotIn("receipt", report)

    def test_malformed_status_not_copied(self):
        report = self.invoke("malformed-status")
        self.assertEqual(report["result"], "failed")
        self.assertNotIn("http_status", report)

    def test_invalid_update_receipt(self):
        report = self.invoke("invalid-fork-receipt")
        self.assertTrue(self.fork_log.exists())
        self.assertEqual(report["result"], "unverified")
        self.assertNotIn("receipt", report)

    def test_stale_fork(self):
        report = self.invoke("stale")
        self.assertEqual((report["result"], report["fork_after"]), ("unverified", TARGET))

    def test_moving_upstream(self):
        report = self.invoke("moved")
        self.assertEqual(report["result"], "unverified")
        self.assertNotEqual(report["upstream_after"], report["target"])


class WorkflowTest(unittest.TestCase):
    def test_owner_master_dispatch_only(self):
        source = WORKFLOW.read_text()
        self.assertLessEqual(len(source.splitlines()), 200)
        self.assertIn("\non:\n  workflow_dispatch:\n\npermissions:\n  contents: read\n\n", source)
        self.assertIn("    if: >-\n      github.repository_id == '1181564363' &&\n"
                      "      github.actor_id == '58550284' &&\n"
                      "      github.triggering_actor == github.actor &&\n"
                      "      github.ref == 'refs/heads/master'\n", source)
        self.assertIn("persist-credentials: false", source)
        self.assertEqual(source.count("secrets."), 1)
        self.assertEqual(re.findall(r"^\s*(?:- )?run: (.*)$", source, re.M),
                         ["python3 -B scripts/release/sync_winget_fork.py"])
        actions = re.findall(r"^\s*(?:- )?uses: ([^@]+)@", source, re.M)
        self.assertEqual(actions, ["actions/checkout", "actions/upload-artifact"])
        self.assertIn("WINGET_GH_TOKEN: ${{ secrets.WINGET_GH_TOKEN }}\n"
                      "        run: python3 -B scripts/release/sync_winget_fork.py", source)
        self.assertNotRegex(source, r"(?i)komac|sync-external|build-and-release|submission|continue-on-error")


if __name__ == "__main__":
    unittest.main()
