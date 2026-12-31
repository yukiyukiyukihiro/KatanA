"""任意同期の単体検査で GitHub への要求と更新後の再取得を照合する。"""

import json
import os
from pathlib import Path
import sys


PACKAGE = "manifests/h/HiroyukiFuruno/katana-desktop"
UPSTREAM = "repos/microsoft/winget-pkgs"
LOGIN = "yukiyukiyukihiro"
FORK = f"repos/{LOGIN}/winget-pkgs"
SOURCE, TARGET = "a" * 40, "b" * 40


def ref(sha):
    return {"ref": "refs/heads/master", "object": {"type": "commit", "sha": sha}}


def response(path, mode, updated=False):
    if path == f"{UPSTREAM}/contents/{PACKAGE}":
        if mode == "unavailable":
            print(os.environ["WINGET_GH_TOKEN"], file=sys.stderr)
            raise SystemExit(1)
        return [{"name": "0.22.43" if mode == "published" else "0.22.42", "type": "dir"}]
    if path.startswith("search/issues?"):
        return {"incomplete_results": mode == "partial", "total_count": 1,
                "items": [{"number": 9, "state": "open"}]}
    if path.startswith(f"{UPSTREAM}/pulls/9/files?"):
        pending = mode == "pending" or (mode == "race" and updated)
        version = "0.22.43" if pending else "0.22.430"
        return [{"filename": f"{PACKAGE}/{version}/package.yaml"}]
    return fork_response(path, mode, updated)


def fork_response(path, mode, updated):
    if path == "user":
        if mode == "unknown-fork":
            raise SystemExit(1)
        return {"login": LOGIN, "id": 58550284}
    if path == FORK:
        return {"fork": True, "owner": {"login": LOGIN, "id": 58550284}, "default_branch": "master",
                "id": 1206349262, "full_name": f"{LOGIN}/winget-pkgs",
                "parent": {"id": 197275551, "full_name": "microsoft/winget-pkgs", "default_branch": "master"}}
    if path == f"{UPSTREAM}/git/ref/heads/master":
        return ref("c" * 40 if mode == "moved" and updated else SOURCE)
    if path == f"{FORK}/git/ref/heads/master":
        changed = {"behind", "create-ref-failure", "ahead", "diverged", "stale", "denied",
                   "malformed-status", "race", "moved", "invalid-fork-receipt"}
        return ref(TARGET if mode in changed and (mode == "stale" or not updated) else SOURCE)
    if path == f"{UPSTREAM}/compare/{SOURCE}...{TARGET}?per_page=1":
        return {"status": mode if mode in {"ahead", "diverged"} else "behind",
                "base_commit": {"sha": SOURCE}, "merge_base_commit": {"sha": TARGET},
                "ahead_by": int(mode in {"ahead", "diverged"}), "behind_by": 0 if mode == "ahead" else 117}
    raise ValueError(path)


def request(args, mode):
    log = Path(os.environ["FORK_LOG"])
    assert os.environ["GH_TOKEN"] == os.environ["WINGET_GH_TOKEN"]
    assert args[:3] == ["api", "--hostname", "github.com"]
    if len(args) == 4:
        return response(args[-1], mode, log.exists())
    assert args[3:] == ["--method", "PATCH", "--input", "-", f"{FORK}/git/refs/heads/master"]
    data = json.load(sys.stdin)
    assert data == {"sha": SOURCE, "force": False} and data["force"] is False
    with log.open("x") as stream:
        json.dump(data, stream)
    if mode in {"denied", "malformed-status"}:
        secret = os.environ["WINGET_GH_TOKEN"]
        print(json.dumps({"status": "403" if mode == "denied" else f"403 {secret}", "message": secret}))
        print(secret, file=sys.stderr)
        raise SystemExit(1)
    if mode == "invalid-fork-receipt":
        return {"message": os.environ["WINGET_GH_TOKEN"]}
    return ref(SOURCE)


if __name__ == "__main__":
    print(json.dumps(request(sys.argv[1:], os.environ["KOMAC_MODE"])))
