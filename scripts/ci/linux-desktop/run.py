"""Linux の接続層だけを製品のソースと固定した依存でビルドする。"""

import os
from pathlib import Path
import shutil
import subprocess
import sys
import tomllib


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def graph(lock):
    packages = tomllib.loads(lock.read_text(encoding="utf-8"))["package"]
    return {(p["name"], p["version"], p.get("checksum")) for p in packages}


def build(root):
    locked = graph(ROOT / "Cargo.lock")
    deps = []
    for name in ("accesskit", "accesskit_winit", "winit", "zbus", "pollster"):
        version, = [version for package, version, _ in locked if package == name]
        deps.append(f'{name} = "={version}"')
    manifest = """[workspace]
[package]
name = "katana-desktop-probe"
version = "0.0.0"
edition = "2024"
publish = false
[patch.crates-io]
accesskit_unix = { path = "bridge" }
[dependencies]
"""
    (root / "Cargo.toml").write_text(manifest + "\n".join(deps) + "\n", encoding="utf-8")
    shutil.copyfile(ROOT / "Cargo.lock", root / "Cargo.lock")
    shutil.copytree(ROOT / "vendor/katana-linux-accessibility", root / "bridge")
    shutil.copytree(ROOT / "crates/katana-platform/src/os_theme", root / "src/os_theme")
    shutil.copyfile(HERE / "probe.rs", root / "src/main.rs")
    env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"))
    subprocess.run(["cargo", "tree", "--depth", "1"], cwd=root, env=env, check=True)
    extra = graph(root / "Cargo.lock") - locked - {("katana-desktop-probe", "0.0.0", None)}
    if extra:
        raise RuntimeError(f"dependencies outside the application lock: {sorted(extra)}")
    subprocess.run(["cargo", "build", "--locked"], cwd=root, env=env, check=True)
    return root / "target/debug/katana-desktop-probe"


def main():
    if sys.platform != "linux":
        raise RuntimeError("requires Linux with Xvfb, the GTK settings portal and AT-SPI")
    root = Path(os.environ["KATANA_SCRATCH_DIR"]).resolve()
    app = build(root)
    home = root / "home"
    home.mkdir(mode=0o700)
    runtime = home / "runtime"
    runtime.mkdir(mode=0o700)
    # 新しいセッションにホストの D-Bus や dconf 設定を引き継がない。
    env = dict(PATH=os.environ["PATH"], HOME=str(home), XDG_RUNTIME_DIR=str(runtime),
               KATANA_SCRATCH_DIR=str(root), XDG_CURRENT_DESKTOP="GNOME", GDK_BACKEND="x11")
    subprocess.run(["xvfb-run", "-a", "dbus-run-session", "--", sys.executable,
                    str(HERE / "check.py"), str(app)], env=env, cwd=root, check=True)


if __name__ == "__main__":
    main()
