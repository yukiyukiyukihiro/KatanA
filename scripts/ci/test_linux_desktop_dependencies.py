"""Linux の配色取得と読み上げ支援の両方で修正版を使う。"""

from pathlib import Path
import tomllib
import unittest


ROOT = Path(__file__).resolve().parents[2]
BRIDGE = ROOT / "vendor/katana-linux-accessibility"


def dependencies(packages, name):
    package, = [p for p in packages if p["name"] == name]
    return {dep.split(" ")[0] for dep in package.get("dependencies", [])}


class LinuxDesktopDependencies(unittest.TestCase):
    def test_application_and_screenshot_use_the_same_unix_adapter(self):
        resolved = set()
        for root in (ROOT, ROOT / "scripts/screenshot"):
            with self.subTest(root=root):
                manifest = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
                adapter = manifest["patch"]["crates-io"]["accesskit_unix"]
                self.assertEqual((root / adapter["path"]).resolve(), BRIDGE)
                packages = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))["package"]
                self.assertIn("accesskit_winit", dependencies(packages, "egui-winit"))
                self.assertIn("accesskit_unix", dependencies(packages, "accesskit_winit"))
                self.assertEqual(dependencies(packages, "accesskit_unix"), {"nexaccess-unix"})
                self.assertIn("zbus", dependencies(packages, "nexaccess-unix"))
                self.assertIn("zbus", dependencies(packages, "katana-platform"))
                # 片方の経路だけに旧版が残った場合も検出する。脆弱性判定は cargo-deny が担う。
                versions = [p["version"] for p in packages if p["name"] == "zbus"]
                self.assertEqual(len(versions), 1, versions)
                self.assertGreaterEqual(tuple(map(int, versions[0].split("."))), (6, 11, 0))
                resolved.add(versions[0])
        self.assertEqual(len(resolved), 1, resolved)

    def test_bridge_is_private_and_uses_the_published_backend(self):
        manifest = tomllib.loads((BRIDGE / "Cargo.toml").read_text(encoding="utf-8"))
        self.assertIs(manifest["package"]["publish"], False)
        backend = manifest["dependencies"]["nexaccess-unix"]
        self.assertNotIn("git", backend)
        self.assertNotIn("path", backend)
        self.assertIn("version", backend)
