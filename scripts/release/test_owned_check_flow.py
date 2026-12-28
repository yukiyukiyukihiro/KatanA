"""Keep the owner command singular and its native contract tools available."""

import ast
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]
OWNER_ENTRY = "run: python3 scripts/release/run-owned-push-check.py"
TOOLS_ENTRY = "run: brew install lefthook just"


def verify_tools_before_readiness(workflow: str):
    checks = ["tool: just", "sudo apt-get install -y zsh python3-venv", "npm install --global lefthook@2.3.3"]
    if "  release-check:" in workflow:
        job = workflow.split("  release-check:", 1)[1]
        checks += [TOOLS_ENTRY, "runs-on: ${{ needs.local-evidence.result == 'success' && needs.local-evidence.outputs.proof != '' && 'ubuntu-latest' || 'macos-latest' }}"]
    else:
        job = workflow.split("  preflight:", 1)[1].split("  source_ci:", 1)[0]
        checks += ["runs-on: ubuntu-24.04", "cargo fetch --locked --target x86_64-unknown-linux-gnu"]
    readiness = job.find("./scripts/release/check-pr-ready.sh")
    for command in checks:
        if not 0 <= job.find(command) < readiness:
            raise ValueError(f"missing readiness prerequisite: {command}")


class OwnedCheckFlowTests(unittest.TestCase):
    def test_pre_push_has_one_fixed_owner_entrypoint(self):
        source = (ROOT / "lefthook.yml").read_text()
        push = source.split("pre-push:\n", 1)[1].split("pre-pr:\n", 1)[0]
        self.assertEqual(push.count(OWNER_ENTRY), 1)
        self.assertNotIn("run: just check\n", push)
        tree = ast.parse((ROOT / "scripts/release/owner_verification.py").read_text())
        commands = [ast.literal_eval(node.value) for node in tree.body if isinstance(node, ast.Assign)
                    and any(isinstance(target, ast.Name) and target.id == "COMMAND" for target in node.targets)]
        self.assertEqual(commands, [["just", "check-push"]])

    def test_native_cloud_gates_install_contract_tools_first(self):
        for name in ("build-and-release.yml", "release-readiness.yml"):
            with self.subTest(name=name):
                workflow = (ROOT / ".github/workflows" / name).read_text()
                verify_tools_before_readiness(workflow)
                tools = ["tool: just", "zsh python3-venv", "lefthook@2.3.3"]
                tools.append(TOOLS_ENTRY if name == "release-readiness.yml" else "cargo fetch --locked")
                for tool in tools:
                    with self.subTest(tool=tool), self.assertRaises(ValueError):
                        verify_tools_before_readiness(workflow.replace(tool, "echo skipped"))


if __name__ == "__main__":
    unittest.main()
