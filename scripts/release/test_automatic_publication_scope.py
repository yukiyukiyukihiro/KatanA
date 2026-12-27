"""手動公開の廃止に製品、保管記録、別の手順を混ぜた場合の拒否を確認する。"""

from pathlib import Path
import unittest

from automatic_publication_scope import TRANSITION, WORKFLOW, READINESS, SPEC, transition_matches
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
