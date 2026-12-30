"""提出用フォークの同一性、比較と再確認の境界を検査する。"""

import json
import subprocess
import unittest

from registry_sync_fixture import RegistrySyncFixture
from winget_fork import synchronize
from winget_read_fixture import FORK, UPSTREAM, TARGET, SOURCE, ref, response
from winget_submission import prepare, update_error_codes


class WinGetForkTests(unittest.TestCase):
    def test_only_http_errors_and_positive_exit_codes_are_reported(self):
        for data, expected in (
            (b'{"status":429}', (1, 429)), (b'{"status":"503"}', (1, 503)),
            (b'{"status":200}', (1,)), (b'{"status":"403\\nSECRET"}', (1,)),
            (b'{}', (1,)), (b'[]', (1,)), (b'invalid', (1,)), (None, (1,)),
        ):
            with self.subTest(data=data):
                error = subprocess.CalledProcessError(1, ["gh"], output=data)
                self.assertEqual(update_error_codes(error), expected)
        self.assertEqual(update_error_codes(subprocess.CalledProcessError(-9, ["gh"])), ())

    def test_wrong_identity_or_inconsistent_comparison_never_writes(self):
        compare = f"{UPSTREAM}/compare/{SOURCE}...{TARGET}?per_page=1"
        for endpoint, values in (
            ("user", {"id": 99}), ("user", {"login": "other"}),
            (FORK, {"fork": False}), (FORK, {"owner": {"id": 99, "login": "other"}}),
            (FORK, {"full_name": "other/winget-pkgs"}), (FORK, {"id": 99}),
            (FORK, {"default_branch": "feature"}), (FORK, {"parent": {}}),
            (FORK, {"parent": {"id": 197275551, "full_name": "other/winget-pkgs"}}),
            (f"{FORK}/git/ref/heads/master", {"ref": "refs/heads/other"}),
            (f"{UPSTREAM}/git/ref/heads/master", ref("invalid")),
            (compare, {"ahead_by": False}), (compare, {"behind_by": -1}),
            (compare, {"status": "ahead"}), (compare, {"merge_base_commit": {"sha": SOURCE}}),
            (compare, {"base_commit": {"sha": TARGET}}), (compare, {"behind_by": 0}),
        ):
            with self.subTest(endpoint=endpoint, values=values):
                def api(path, **kwargs):
                    self.assertFalse(kwargs)
                    item = response(path, "behind")
                    return {**item, **values} if path == endpoint else item

                self.assertEqual(synchronize(api), ("unknown", "blocked"))

    def test_update_failure_or_false_receipt_is_not_success(self):
        for failure, expected in (("receipt", "unverified"), ("timeout", "failed"), ("read", "unverified")):
            with self.subTest(failure=failure):
                writes = []

                def api(path, **kwargs):
                    if kwargs:
                        writes.append((path, kwargs))
                        if failure == "timeout":
                            raise subprocess.TimeoutExpired("gh", 30)
                        return ref(TARGET if failure == "receipt" else SOURCE)
                    if writes and failure == "read":
                        raise OSError("failed to read ref")
                    return response(path, "behind", bool(writes))

                self.assertEqual(synchronize(api), ("behind", expected))
                self.assertEqual(writes, [(f"{FORK}/git/refs/heads/master", {"fast_forward_to": SOURCE})])

    def test_version_registered_during_fork_inspection_is_skipped(self):
        inspected = False

        def api(path, **kwargs):
            nonlocal inspected
            self.assertFalse(kwargs)
            inspected |= path == f"{FORK}/git/ref/heads/master"
            return response(path, "published" if inspected else "success")

        self.assertEqual(prepare("0.22.43", api), ("already_published", "synchronized", "not_needed"))

    def test_duplicates_and_incomplete_search_do_not_access_fork(self):
        for mode, state in (("pending", "submission_pending"), ("partial", "submission_state_unknown"),
                            ("published", "already_published")):
            with self.subTest(mode=mode):
                def api(path, **kwargs):
                    self.assertFalse(kwargs)
                    self.assertNotEqual(path, "user")
                    return response(path, mode)

                self.assertEqual(prepare("0.22.43", api), (state, "not_checked", "not_checked"))


class WinGetForkOutcomeTests(RegistrySyncFixture):
    def test_unsafe_or_unverified_fork_blocks_only_winget(self):
        for mode, before, sync, reason in (
            ("ahead", "ahead", "blocked", "fork_not_safe"),
            ("diverged", "diverged", "blocked", "fork_not_safe"),
            ("unknown-fork", "unknown", "blocked", "fork_not_safe"),
            ("denied", "behind", "failed", "fork_sync_failed"),
            ("malformed-status", "behind", "failed", "fork_sync_failed"),
            ("stale", "behind", "unverified", "fork_sync_unverified"),
            ("moved", "behind", "unverified", "fork_sync_unverified"),
            ("race", "behind", "verified", "submission_pending"),
        ):
            with self.subTest(mode=mode):
                self.fork_log.unlink(missing_ok=True)
                self.command_log.write_text("")
                result = self._run(komac_mode=mode)
                self.assertEqual(result.returncode, 0)
                targets = self._targets(self._result())
                target = targets["winget"]
                self.assertEqual((target["fork_status"], target["fork_sync"]), (before, sync))
                self.assertEqual(target["status"], "skipped" if mode == "race" else "failed")
                self.assertEqual(target["reason"], reason)
                if mode == "denied":
                    self.assertEqual((target["updater_exit_code"], target["http_status"]), (1, 403))
                    self.assertIn(b"WinGet fork update: exit=1, http=403", result.stdout)
                elif mode == "malformed-status":
                    self.assertEqual(target["updater_exit_code"], 1)
                    self.assertIsNone(target["http_status"])
                else:
                    self.assertNotIn("http_status", target)
                self.assertTrue(all(targets[name]["status"] == "success" for name in ("homebrew", "linuxbrew")))
                self.assertEqual(self.fork_log.exists(), before == "behind")
                self.assertNotIn("submit", [json.loads(row)[0] for row in self.command_log.read_text().splitlines()])
                self._assert_secret_not_logged(result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
