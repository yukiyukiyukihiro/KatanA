"""専用の仮想画面とセッションバスで実行する Linux デスクトップ受け入れ試験。"""

import os
from pathlib import Path
import subprocess
import sys
import time

import pyatspi


def command(*args, env=None):
    return subprocess.check_output(args, env=env, text=True, timeout=15).strip()


def until(description, query):
    end = time.monotonic() + 15
    while time.monotonic() < end:
        result = query()
        if result:
            return result
        time.sleep(0.1)
    raise TimeoutError(description)


def read_scheme():
    return command(
        "gdbus", "call", "--session", "--dest", "org.freedesktop.portal.Desktop",
        "--object-path", "/org/freedesktop/portal/desktop",
        "--method", "org.freedesktop.portal.Settings.ReadOne",
        "org.freedesktop.appearance", "color-scheme",
    )


def verify_theme(app):
    offline = dict(os.environ, DBUS_SESSION_BUS_ADDRESS="unix:path=/nonexistent")
    if command(app, "theme", env=offline) != "None":
        raise AssertionError("theme must be unspecified without a session")
    for setting, value, expected in (
        ("prefer-dark", 1, "Some(true)"),
        ("prefer-light", 2, "Some(false)"),
        ("default", 0, "None"),
    ):
        command("gsettings", "set", "org.gnome.desktop.interface", "color-scheme", setting)
        until(setting, lambda: f"uint32 {value}" in read_scheme())
        result = command(app, "theme")
        if result != expected:
            raise AssertionError((setting, result, expected))
        print(setting, result, flush=True)


def find(node, label, depth=0):
    if depth > 5:
        return None
    if node.name == label:
        return node
    for child in node:
        if child:
            match = find(child, label, depth + 1)
            if match is not None:
                return match
    return None


def verify_accessibility(app):
    command("gsettings", "set", "org.gnome.desktop.interface", "toolkit-accessibility", "true")
    command(
        "gdbus", "call", "--session", "--dest", "org.a11y.Bus",
        "--object-path", "/org/a11y/bus", "--method", "org.freedesktop.DBus.Properties.Set",
        "org.a11y.Status", "IsEnabled", "<true>",
    )
    desktop = pyatspi.Registry.getDesktop(0)
    with subprocess.Popen([app]) as process:
        try:
            button = until("button", lambda: find(desktop, "Read document"))
            if button.getRole() != pyatspi.ROLE_PUSH_BUTTON:
                raise AssertionError(button.getRoleName())
            actions = button.queryAction()
            if actions.getName(0) != "click" or not actions.doAction(0):
                raise AssertionError("AT-SPI click failed")
            until("updated label", lambda: find(desktop, "Activated"))
            if process.poll() is not None:
                raise AssertionError(process.returncode)
            print("AT-SPI click and label update passed")
        finally:
            process.terminate()
            process.wait(timeout=5)


if __name__ == "__main__":
    # 実利用中の設定は変更せず、起動元が用意した専用環境の中だけで実行する。
    if Path(os.environ["HOME"]).resolve() != Path(os.environ["KATANA_SCRATCH_DIR"]).resolve() / "home":
        raise RuntimeError("run via just test-linux-desktop")
    verify_theme(sys.argv[1])
    verify_accessibility(sys.argv[1])
