"""Untrusted release inputs must never reach workflow outputs unvalidated."""
from pathlib import Path
import subprocess
import tempfile
import unittest

SCRIPT = Path(__file__).with_name("get-version.sh").resolve()


class VersionValidationTest(unittest.TestCase):
    def run_version(self, event, branch, output_path):
        return subprocess.run(["bash", str(SCRIPT), event, branch, str(output_path)],
                              capture_output=True, text=True, timeout=20)

    def run_with_output(self, event, branch):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory) / "output"
            out.write_text("existing=true\n")
            result = self.run_version(event, branch, out)
            return result.returncode, out.read_text()

    def test_valid_pull_request_branch_is_normalized(self):
        code, output = self.run_with_output("pull_request", "release/v0.22.47")
        self.assertEqual(code, 0)
        self.assertEqual(output, "existing=true\nversion=v0.22.47\nversion_bare=0.22.47\n")

    def test_invalid_input_never_writes_outputs(self):
        for event, branch in (("workflow_dispatch", "release/v1.2.3"),
                              ("push", "release/v1.2.3"),
                              ("pull_request", "release/v01.2.3"),
                              ("pull_request", "release/v1.02.3"),
                              ("pull_request", "release/v1.2.03"),
                              ("pull_request", "release/v1.2.3-rc1"),
                              ("pull_request", "release/v1.2.3-batch"),
                              ("pull_request", "release/v1.2.3\nversion=malicious"),
                              ("pull_request", "release/v1.2.3;touch file"),
                              ("pull_request", "")):
            with self.subTest(event=event, branch=branch):
                code, output = self.run_with_output(event, branch)
                self.assertNotEqual(code, 0)
                self.assertEqual(output, "existing=true\n")

    def test_old_argument_shape_is_rejected_without_writing_outputs(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory) / "output"
            out.write_text("existing=true\n")
            result = subprocess.run(["bash", str(SCRIPT), "pull_request", "", "release/v1.2.3", str(out)],
                                    capture_output=True, text=True, timeout=20)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(out.read_text(), "existing=true\n")


if __name__ == "__main__":
    unittest.main()
