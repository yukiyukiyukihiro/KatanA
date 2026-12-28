"""手動公開の廃止に製品、保管記録、別の手順を混ぜた場合の拒否を確認する。"""

from pathlib import Path
import subprocess
import unittest

from automatic_publication_scope import (AUTOMATIC_BRANCH, COMBINED, RUNNERS, TRANSITION, WORKFLOW,
                                         READINESS, SPEC, synchronized_history, transition_matches)
import test_maintenance_scope as fixture


class AutomaticPublicationScope(unittest.TestCase):
    def test_only_the_complete_one_way_transition_is_allowed(self):
        self.assertEqual(set(TRANSITION), {WORKFLOW, READINESS, SPEC})
        changes = [f":100644 100644 {old} {new} M\t{path}" for path, (old, new) in TRANSITION.items()]
        self.assertTrue(transition_matches(changes))
        for i, (path, (old, new)) in enumerate(TRANSITION.items()):
            for mutation in (
                    [], [changes[i].replace(new, old)], [changes[i].replace(old, new)],
                    [f":100644 100644 {new} {old} M\t{path}"],
                    [changes[i].replace("100644 100644", "100644 100755")],
                    [changes[i].replace(path, "openspec/changes/archive/tasks.md")],
                    [changes[i], changes[i]], [changes[i], changes[i].replace(path, "Cargo.lock")]):
                with self.subTest(path=path, mutation=mutation):
                    self.assertFalse(transition_matches(changes[:i] + mutation + changes[i+1:]))

    def test_linux_runner_change_is_distinct_from_trigger_and_archive_transitions(self):
        for expected in (RUNNERS, COMBINED):
            changes = [f":100644 100644 {old} {new} M\t{path}" for path, (old, new) in expected.items()]
            self.assertTrue(transition_matches(changes, expected))
            self.assertFalse(transition_matches(changes, TRANSITION))
            self.assertFalse(transition_matches(changes + ["scripts/release/extra.sh"], expected))
            for token in ("100644", WORKFLOW, *expected[WORKFLOW]):
                with self.subTest(token=token):
                    self.assertFalse(transition_matches([c.replace(token, "wrong") for c in changes], expected))

    def test_base_sync_preserves_the_exact_submitted_patch(self):
        case = fixture.MaintenanceScopeTests()
        self.addCleanup(case.doCleanups)
        case.setUp()
        original = case.base
        case.git("switch", "master")
        case.write("release.txt", "new release")
        base = case.commit("release")
        case.git("switch", fixture.BRANCH)
        case.git("merge", "-qm", "merge exact base", base)
        merge = case.git("rev-parse", "HEAD")

        def raw_git(*args):
            return subprocess.check_output(["git", *args], cwd=case.root)

        def history(head, branch=AUTOMATIC_BRANCH, target=base):
            return synchronized_history(raw_git, target, {"sha": head, "ref": branch})

        start, commits, sync = history(merge)
        self.assertEqual((start, sync), (original, merge))
        self.assertEqual(commits, [(case.head, [original]), (merge, [case.head, base])])
        # 差分が等しくても公開手順を2段階で検査していない履歴には同期を許可しない。
        case.base, case.head = base, merge
        self.assertNotEqual(case.check(branch=AUTOMATIC_BRANCH).returncode, 0)
        with self.assertRaises(ValueError):
            history(merge, "release/ci-maintenance-other")
        with self.assertRaises(ValueError):
            history(merge, target=original)
        case.write("release.txt", "modified during sync")
        case.git("add", "release.txt")
        invalid = case.git("commit-tree", case.git("write-tree"), "-p", commits[0][0], "-p", base, "-m", "changed")
        with self.assertRaisesRegex(ValueError, "submitted patch"):
            history(invalid)

    def test_pr_name_alone_cannot_modify_the_publisher_or_spec(self):
        case = fixture.MaintenanceScopeTests()
        self.addCleanup(case.doCleanups)
        case.setUp()
        case.write(WORKFLOW, "on:\n  pull_request:\n    paths-ignore:\n      - 'scripts/**'\n")
        case.base = case.commit("base")
        for path in (WORKFLOW, READINESS, SPEC):
            case.write(path, (Path(__file__).resolve().parents[2] / path).read_text())
        case.head = case.commit("correct files but unknown predecessor")
        result = case.check(branch="release/ci-maintenance-automatic-publish")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("maintenance cannot change publication inputs", result.stderr)


if __name__ == "__main__":
    unittest.main()
