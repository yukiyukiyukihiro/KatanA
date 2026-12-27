"""Rust の更新を受け入れ、古いバイナリでの長時間検査を防ぐ。"""
import re
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch

import collect
import github
from receipt import check_platform
from rust_channel import MAC, LINUX, parse_channel, parse_compiler
from test_receipt import NOW, STABLE, TARGET, comment, example


def manifest(version, commit):
    return f'''manifest-version = "2"
[pkg.rustc]
version = "{version} ({commit[:9]} 2026-12-22)"
git_commit_hash = "{commit}"
[pkg.rustc.target.{MAC}]
available = true
[pkg.rustc.target.{LINUX}]
available = true
'''.encode()


def rustc(version, commit):
    return f"rustc {version}\ncommit-hash: {commit}\nhost: {MAC}\nrelease: {version}\n"


class RustChannelTest(unittest.TestCase):
    def test_compiler_rolls_forward_without_a_source_change(self):
        for release, commit in (("1.100.1", "1"*40), ("1.101.0", "2"*40), ("1.102.0", "3"*40)):
            with self.subTest(version=release):
                stable = parse_channel(manifest(release, commit))
                local = parse_compiler(rustc(release, commit))
                self.assertEqual(stable, (release, commit))
                self.assertEqual(local, stable)
                tools = example()["tools"]
                tools.update(rust=local[0], rust_commit=local[1])
                check_platform(tools, stable)
                with self.assertRaises(ValueError):
                    check_platform(tools, (release, commit[:-1]+"0"))

    def test_reject_incomplete_channel_or_non_stable_build(self):
        raw = manifest("1.101.0", "a"*40)
        for broken in (
            raw.replace(b"1.101.0", b"1.101.0-beta.1"),
            raw.replace(b'"2"', b'"3"'),
            raw.replace(b"a"*40, b"b"*40),
            raw.replace(b"a"*40, b"a"*39),
            raw.replace(b"true", b"false", 1),
            raw.replace(LINUX.encode(), b"unknown"),
            b"",
        ):
            with self.assertRaises((ValueError, KeyError)):
                parse_channel(broken)

    def test_native_host_and_identity_are_unambiguous(self):
        raw = rustc("1.101.0", "a"*40)
        for broken in (raw.replace(MAC, LINUX), raw+"release: 1.100.1\n", raw.split("host:")[0]):
            with self.assertRaises(ValueError):
                parse_compiler(broken)

    def test_stale_machine_fails_before_collecting_results(self):
        with (patch("collect.published", return_value=("1.102.0", "2"*40)),
              patch("measure.platform.system", return_value="Darwin"),
              patch("measure.platform.machine", return_value="arm64"),
              patch("measure.platform.mac_ver", return_value=("27.2",)),
              patch("measure.platform.python_version", return_value="3.14.3"),
              patch("measure.local_compiler", return_value=("1.101.0", "1"*40)),
              patch("measure.tool", side_effect=["1.59.0", "1.99.1", "0.9.4", "0.8.0"]),
              patch("collect.execute") as heavy, patch("collect.master") as lookup):
            with self.assertRaisesRegex(ValueError, "Expected Rust stable 1.102.0"):
                collect.collect(1, False)
            lookup.assert_not_called()
            heavy.assert_not_called()

    def test_unavailable_manifest_does_not_start_checks(self):
        with (patch("collect.published", side_effect=subprocess.TimeoutExpired("curl", 30)),
              patch("collect.execute") as heavy):
            with self.assertRaises(subprocess.TimeoutExpired):
                collect.collect(1, False)
            heavy.assert_not_called()

    def test_verifier_uses_independent_channel_on_every_admission(self):
        current = comment()
        current["issue_url"] = f"https://api.github.com/repos/{TARGET['repo']}/issues/{TARGET['pr']}"
        with (patch("github.comments", return_value=[current]),
              patch("github.remote", return_value=current),
              patch("github.time.time", return_value=NOW),
              patch("github.published", side_effect=(STABLE, ("1.102.0", "c"*40)))):
            self.assertEqual(github.current_evidence(TARGET), (current["id"], example()))
            with self.assertRaises(ValueError):
                github.current_evidence(TARGET)

    def test_no_channel_request_for_pr_without_evidence(self):
        with patch("github.comments", return_value=[]), patch("github.published") as lookup:
            with self.assertRaises(ValueError):
                github.current_evidence(TARGET)
            lookup.assert_not_called()

    def test_regular_ci_installs_the_stable_channel(self):
        workflows = Path(__file__).resolve().parents[3] / ".github/workflows"
        for name in ("test-and-build.yml", "release-readiness.yml"):
            text = (workflows / name).read_text(encoding="utf-8")
            self.assertEqual(set(re.findall(r"^ +toolchain: (\S+)", text, re.M)), {"stable"})
