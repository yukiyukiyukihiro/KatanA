"""長い検査の開始前に、ホストと実際の検査コンテナを公式 stable に揃える。"""

import subprocess

from mac_evidence.rust_channel import LINUX, MAC, parse_compiler, published

CONTAINER_HOSTS = (LINUX, "aarch64-unknown-linux-gnu")
LOCAL_HOSTS = (*CONTAINER_HOSTS, MAC, "x86_64-apple-darwin", "x86_64-pc-windows-msvc")


def require_compiler(label, output, hosts, expected):
    actual = parse_compiler(output, hosts)
    if actual != expected:
        raise ValueError(f"{label}: Rust {actual[0]} ({actual[1]}), expected stable "
                         f"{expected[0]} ({expected[1]})")
    print(f"{label}: Rust {actual[0]} ({actual[1]})", flush=True)


def check_local():
    stable = published()
    local = subprocess.check_output(["rustc", "-vV"], text=True, timeout=45)
    require_compiler("local", local, LOCAL_HOSTS, stable)
    return stable


def build_checked_image(compose, service, environment):
    stable = check_local()
    base = ["docker", "compose", "-f", str(compose)]
    # rust のコンテナ配布は stable の公開より遅れる。版をビルド入力にして古い層の再利用を防ぐ。
    subprocess.run([*base, "build", "--build-arg", f"KATANA_RUST_TOOLCHAIN={stable[0]}", service],
                   check=True, env=environment)
    probe = [*base, "run", "--rm", "--no-deps", "-T", "--entrypoint", "rustc", service, "-vV"]
    result = subprocess.check_output(probe, text=True, env=environment, timeout=90)
    require_compiler(service, result, CONTAINER_HOSTS, stable)


if __name__ == "__main__":
    check_local()
