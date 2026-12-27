"""通常の検査に使う stable を、証跡の提出側と検証側で独立して取得する。"""
import os
import re
import subprocess
import tomllib


MANIFEST = "https://static.rust-lang.org/dist/channel-rust-stable.toml"
MAC = "aarch64-apple-darwin"
LINUX = "x86_64-unknown-linux-gnu"


def parse_channel(raw: bytes) -> tuple[str, str]:
    data = tomllib.loads(raw.decode("utf-8"))
    compiler = data["pkg"]["rustc"]
    if data["manifest-version"] != "2" or not all(
        compiler["target"][host]["available"] is True for host in (MAC, LINUX)
    ):
        raise ValueError("Rust stable is unavailable for a required host")
    match = re.fullmatch(r"(\d+\.\d+\.\d+) \(([0-9a-f]{9}) \d{4}-\d{2}-\d{2}\)", compiler["version"])
    commit = compiler["git_commit_hash"]
    if not match or not re.fullmatch("[0-9a-f]{40}", commit) or not commit.startswith(match[2]):
        raise ValueError("Invalid stable rustc identity")
    return match[1], commit


def published():
    # CI の toolchain: stable が参照する配布元を固定し、提出者が示した版は基準に使わない。
    prefix = [] if os.environ.get("GITHUB_ACTIONS") == "true" else ["rtk", "proxy"]
    result = subprocess.check_output(
        [*prefix, "curl", "-q", "--fail", "--silent", "--show-error", "--retry", "1",
         "--max-time", "12", "--proto", "=https", MANIFEST], timeout=30
    )
    return parse_channel(result)


def parse_compiler(output: str, hosts=(MAC,)) -> tuple[str, str]:
    values = {}
    for line in output.splitlines():
        key, sep, value = line.partition(": ")
        if sep and key in ("release", "commit-hash", "host"):
            if key in values:
                raise ValueError("Conflicting rustc identity")
            values[key] = value
    if values.get("host") not in hosts:
        raise ValueError(f"Unexpected rustc host, expected one of {hosts}")
    return values["release"], values["commit-hash"]


def local_compiler():
    result = subprocess.check_output(
        ["rtk", "proxy", "rustc", "+stable", "-vV"], text=True, timeout=45
    )
    return parse_compiler(result)


def check_compiler(tools, stable):
    if (tools["rust"], tools["rust_commit"]) != stable:
        raise ValueError(f"Expected Rust stable {stable[0]} ({stable[1]}), "
                         f"found {tools['rust']} ({tools['rust_commit']})")
