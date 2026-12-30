"""macOSローカル計画とtest-and-build.ymlの同期契約。"""

from pathlib import Path
from receipt import SETTINGS, canonical, digest
import unittest

from execute import BATCHES, GROUPS, group
from plan import steps


ROOT = Path(__file__).resolve().parents[3]
WORKFLOW = ROOT / ".github/workflows/test-and-build.yml"


class MacPlanContractTest(unittest.TestCase):
    def setUp(self) -> None:
        self.items = steps()
        self.by_phase = dict(self.items)
        self.argv_text = {" ".join(argv) for _, argv in self.items}
        self.workflow = WORKFLOW.read_text(encoding="utf-8")

    def test_phase_names_and_argv_are_stable(self) -> None:
        self.assertEqual(tuple(item for batch in BATCHES for item in batch), GROUPS)
        ordered = [key for batch in GROUPS for key, _ in self.items if group(key) == batch]
        self.assertEqual(ordered, list(self.by_phase))
        self.assertEqual(len(self.items), len(self.by_phase))
        for phase, argv in self.items:
            self.assertRegex(phase, r"^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$")
            self.assertTrue(argv)
            self.assertNotIn("rtk", argv)
            self.assertNotIn("-c", argv)
            self.assertNotIn("-lc", argv)
            self.assertNotIn("&&", argv)
            self.assertNotIn("||", argv)

    def test_required_phases_are_present(self) -> None:
        self.assertEqual(
            {
                "type-check", "resource-contract", "resource-ci", "resource-profiler",
                "resource-observe", "resource-windows-observe", "resource-windows-measure",
                "resource-windows-cache", "resource-windows-shell", "resource-cache-observe",
                "resource-windows-target", "resource-impacted", "cargo-sweep-version",
                "cargo-guard", "isolated-config", "commonmark-cache", "commonmark-trace",
                "cursor-cache", "surface-size", "workspace", "harness", "acceptance",
                "coverage", "inventory", "lint", "native-html",
            },
            set(self.by_phase),
        )

    def test_workflow_commands_are_represented(self) -> None:
        required = (
            "cargo check --workspace",
            "scripts/release/test-draft-ci-contract.py -v",
            "test_ci_resource_contract.py -v",
            "test_native_profiler_job_contract.py -v",
            "test_observe_ci_command.py -v",
            "test_windows_ci_observation_contract.py -v",
            "test_compare_windows_cache_measurements.py -v",
            "test_windows_compiled_cache_contract.py -v",
            "test_windows_shell_entry_contract.py -v",
            "test_observe_compiled_cache.py -v",
            "test_windows_target_cache_identity.py -v",
            "test_impacted.py -v",
            "cargo sweep --version",
            "test_cargo_*guard.py -v",
            "test_isolated_test_config.py -v",
            "lazy_highlighting_tests",
            "just test-commonmark-html-trace",
            "cursor_cache::tests",
            "just test-wgpu-native-surface-size",
            "bash scripts/ci/with-office-test-worker.sh cargo test --workspace",
            "scripts/screenshot/run.sh --request scripts/screenshot/examples/v0-22-38-multi-format-documents.json --output target/multi-format-headless-macOS",
            "python3 -B scripts/release/compare-test-invocations.py --directory target/test-inventory/local",
            "just lint",
        )
        early = " ".join(self.by_phase["resource-ci"])
        self.assertIn("-X warn_default_encoding -W error::EncodingWarning", early)
        self.assertLess(list(self.by_phase).index("resource-ci"), list(self.by_phase).index("type-check"))
        self.assertIn("run: " + early, self.workflow)
        planned = "\n".join(self.argv_text)
        for command in required:
            self.assertIn(command, planned, command)

    def test_macos_commands_match_the_reviewed_plan(self) -> None:
        # 入力名にも test があるため、部分文字列で切り出さず、診断も含めてファイル単位で照合する。
        expected = {
            WORKFLOW: "1f916d3820a8d08fda52907b8c9f79c06836dd8febbc081f6a7f098ce7a13129",
            WORKFLOW.parent / "html-failure-diagnostics.yml":
                "4ac81768191c30a46ea08859e1eb811d81b15b11e4c802fc19a508919a1493f7",
        }
        for path, reviewed in expected.items():
            with self.subTest(workflow=path.name):
                self.assertEqual(digest(path.read_text(encoding="utf-8").encode()), reviewed,
                                 f"Review {path.name} against the local Mac checks before updating its digest")
        self.assertEqual(digest(canonical([steps(), SETTINGS]).encode()),
                         "7ed2e5b5f7e510cfd9c87b1772cf5635b1f9d32d65e62506b21f67ad7e50ac60")

    def test_local_entry_points_verify_the_same_plan_before_building(self) -> None:
        recipes = (ROOT / "just/tests.just").read_text(encoding="utf-8")
        command = "python3 -B -m unittest discover -s scripts/ci/mac_evidence -v"
        self.assertIn("run: " + command, self.workflow)
        self.assertIn("mac-evidence-contract:\n    {{RTK_CMD}}" + command, recipes)
        self.assertIn("mac-evidence pr: mac-evidence-contract\n", recipes)
        self.assertIn("check-push: check-stable-rust mac-evidence-contract ", recipes)
        self.assertIn("test-ci-resource-contract: mac-evidence-contract\n", recipes)
        hook = (ROOT / "lefthook.yml").read_text(encoding="utf-8").split("commit-msg:")[0]
        self.assertIn("run: just mac-evidence-contract", hook)

    def test_only_mac_jobs_can_be_replaced_before_runner_allocation(self):
        matrix = "os: [macos-latest, windows-latest, ubuntu-latest]"
        exclude = """exclude: ${{ fromJSON(needs.docs-scope.outputs.mac_proof != '' && '[{"os":"macos-latest"}]' || '[]') }}"""
        self.assertEqual(self.workflow.count(matrix + "\n        " + exclude), 2)
        accepted = self.workflow.split("  verified-mac:\n")[1].split("  supply-chain:\n")[0]
        self.assertIn("runs-on: ubuntu-latest", accepted)
        self.assertIn("check: ['Test and Build', 'Lint']", accepted)
        self.assertIn("EXPECTED_MAC_PROOF: ${{ needs.docs-scope.outputs.mac_proof }}", accepted)
        self.assertIn("run: python3 -B scripts/ci/mac_evidence/verify.py", accepted)
        self.assertNotIn("continue-on-error", accepted)
        readiness = (WORKFLOW.parent / "release-readiness.yml").read_text(encoding="utf-8")
        self.assertIn("!github.event.pull_request.draft && !cancelled()\n    needs: local-evidence", readiness)
        self.assertIn("needs.local-evidence.result == 'success' && needs.local-evidence.outputs.proof != ''", readiness)
        self.assertIn("if: needs.docs-scope.outputs.mac_proof != ''", accepted)
        self.assertIn("Admit verified macOS evidence ${{ needs.docs-scope.outputs.mac_proof }}", accepted)


if __name__ == "__main__":
    unittest.main()
