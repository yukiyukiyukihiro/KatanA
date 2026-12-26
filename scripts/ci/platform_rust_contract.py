"""ホストと各 Docker 検査に対し、同一の公式版・コミットを要求する。"""

from pathlib import Path
import unittest
from unittest.mock import patch

from platform_rust import CONTAINER_HOSTS, build_checked_image, require_compiler

ROOT = Path(__file__).resolve().parents[2]
STABLE = ("1.101.0", "a" * 40)


def compiler(host, version=STABLE[0], commit=STABLE[1]):
    return f"release: {version}\ncommit-hash: {commit}\nhost: {host}\n"


class PlatformToolchainTest(unittest.TestCase):
    def test_image_must_match_both_release_and_commit(self):
        for host in CONTAINER_HOSTS:
            require_compiler("test", compiler(host), CONTAINER_HOSTS, STABLE)
            for invalid in (compiler(host, "1.100.1"), compiler(host, commit="b" * 40),
                            compiler("aarch64-apple-darwin"), compiler(host) + "release: 1.101.0\n"):
                with self.subTest(host=host, invalid=invalid), self.assertRaises(ValueError):
                    require_compiler("test", invalid, CONTAINER_HOSTS, STABLE)

    def test_local_drift_stops_before_build(self):
        with patch("platform_rust.published", return_value=STABLE), \
                patch("platform_rust.subprocess.check_output", return_value=compiler(CONTAINER_HOSTS[0], "1.100.1")), \
                patch("platform_rust.subprocess.run") as build, self.assertRaisesRegex(ValueError, "local"):
            build_checked_image("compose.yml", "ubuntu-test", {})
        build.assert_not_called()

    def test_rebuilt_image_is_measured_before_the_suite(self):
        for service in ("ubuntu-test", "windows-test"):
            reports = [compiler("aarch64-apple-darwin"), compiler(CONTAINER_HOSTS[0], commit="b" * 40)]
            with patch("platform_rust.published", return_value=STABLE), \
                    patch("platform_rust.subprocess.check_output", side_effect=reports) as probe, \
                    patch("platform_rust.subprocess.run") as build, self.assertRaisesRegex(ValueError, service):
                build_checked_image("compose.yml", service, {})
            self.assertIn("KATANA_RUST_TOOLCHAIN=1.101.0", build.call_args.args[0])
            self.assertEqual(probe.call_args.args[0][-3:], ["rustc", service, "-vV"])

    def test_full_and_push_gates_validate_rust_before_build(self):
        for recipe, file in (("check-full", "maintenance.just"), ("check-push", "tests.just")):
            source = (ROOT / "just" / file).read_text()
            self.assertIn(f"{recipe}: check-stable-rust ", source)
        for name in ("linux", "windows"):
            source = (ROOT / f"platforms/{name}/ci/Dockerfile").read_text()
            self.assertIn('rustup default "$KATANA_RUST_TOOLCHAIN"', source)
