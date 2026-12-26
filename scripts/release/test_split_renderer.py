"""KRR の分離後も V8 の実装と所有元が一意であることを確認する。"""
import importlib.util
from pathlib import Path
import tempfile
import unittest

path = Path(__file__).with_name("test-render-dependency-contract.py")
spec = importlib.util.spec_from_file_location("renderer_fixtures", path)
fixtures = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fixtures)


class SplitRenderer(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.base = Path(scratch.name)
        self.graph = fixtures.valid_metadata()
        packages = self.graph["packages"]
        packages[0]["dependencies"][0]["req"] = "=0.4.28"
        packages[3] = fixtures.package("katana-render-runtime", "0.4.28")
        self.engine = fixtures.package("katana-js-runtime", "0.1.2")
        self.engine["manifest_path"] = str(self.base / "Cargo.toml")
        packages[4] = self.engine
        self.edges = [{"id": packages[3]["id"], "dependencies": ["diagram"]},
                      {"id": "diagram", "dependencies": [self.engine["id"]]}]
        self.graph["resolve"] = {"nodes": self.edges}
        self.vendor = self.base / "vendor/private-v8"
        (self.vendor / "src").mkdir(parents=True)
        (self.vendor / "src/mod.rs").touch()
        (self.vendor / "build.rs").touch()

    def test_real_owner_required(self):
        self.assertEqual([], fixtures.MODULE.validate(self.graph))
        (self.vendor / "build.rs").unlink()
        self.assertIn("renderer private V8 source is missing", fixtures.MODULE.validate(self.graph))

    def test_split_renderer_cannot_revert_to_external_v8_on_a_patch_update(self):
        packages = self.graph["packages"]
        for version in ("0.4.27", "0.4.28", "0.4.29"):
            with self.subTest(version=version):
                packages[0]["dependencies"][0]["req"] = "=" + version
                packages[3] = fixtures.package("katana-render-runtime", version)
                self.edges[0]["id"] = packages[3]["id"]
                packages[4] = self.engine
                self.assertEqual([], fixtures.MODULE.validate(self.graph))
                packages[4] = fixtures.package("v8", "152.2.0")
                errors = fixtures.MODULE.validate(self.graph)
                self.assertIn("split renderer must resolve one published JavaScript runtime", errors)
                self.assertTrue(any("exactly 0 v8" in error for error in errors))

    def test_rejects_unrelated_runtime(self):
        self.edges[1]["dependencies"].clear()
        self.assertTrue(fixtures.MODULE.validate(self.graph))

    def test_rejects_unexpected_renderer_versions(self):
        for version in (None, "0.4.28-beta", "0.4", "0.4.28x"):
            self.graph["packages"][3]["version"] = version
            self.assertIn("release graph requires a stable renderer version", fixtures.MODULE.validate(self.graph))

    def test_rejects_multiple_runtimes_or_external_v8(self):
        for name in ("katana-js-runtime", "v8"):
            self.graph["packages"].append(fixtures.package(name, "1.0.0"))
            self.assertTrue(fixtures.MODULE.validate(self.graph))
            self.graph["packages"].pop()

    def test_rejects_path_runtime(self):
        self.engine["source"] = None
        self.assertTrue(fixtures.MODULE.validate(self.graph))


if __name__ == "__main__":
    unittest.main()
