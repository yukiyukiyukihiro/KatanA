"""WinGet の重複検査と、検証済みマニフェストの申請前処理。"""

import json
import os
import re
import subprocess
import sys
from urllib.parse import urlencode

from winget_fork import FAILED_READ, UPSTREAM, synchronize

PACKAGE = "HiroyukiFuruno.katana-desktop"
MANIFEST = "manifests/h/HiroyukiFuruno/katana-desktop"


def github(path, *, fast_forward_to=None):
    # 送信先は固定し、gh の失敗出力やユーザー名は結果に含めない。
    env = {**os.environ, "GH_TOKEN": os.environ["WINGET_GH_TOKEN"]}
    args = ["gh", "api", "--hostname", "github.com"]
    body = None
    if fast_forward_to is not None:
        args.extend(["--method", "PATCH", "--input", "-"])
        body = json.dumps({"sha": fast_forward_to, "force": False}).encode()
    raw = subprocess.run(
        [*args, path], input=body, env=env, check=True,
        stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, timeout=30,
    )
    return json.loads(raw.stdout)


def directory_versions(entries):
    if not isinstance(entries, list) or not entries or len(entries) >= 1000:
        raise ValueError("incomplete directory listing")
    if any(not isinstance(item, dict) or not isinstance(item.get("name"), str)
           or item.get("type") != "dir" for item in entries):
        raise ValueError("unexpected manifest directory")
    return {item["name"] for item in entries}


def pending(version, get):
    query = urlencode({"q": f'repo:{UPSTREAM} is:pr is:open "{PACKAGE}"', "per_page": 100})
    result = get("search/issues?" + query)
    rows = result["items"]
    if (result["incomplete_results"] is not False or not isinstance(rows, list)
            or type(result["total_count"]) is not int or len(rows) != result["total_count"]):
        raise ValueError("incomplete pull request search")
    for item in rows:
        number = item["number"]
        if type(number) is not int or number <= 0 or item["state"] != "open":
            raise ValueError("unexpected pull request")
        files = get(f"repos/{UPSTREAM}/pulls/{number}/files?per_page=100")
        if not isinstance(files, list) or not files or len(files) >= 100:
            raise ValueError("incomplete pull request file list")
        for file in files:
            path = file["filename"]
            if not isinstance(path, str):
                raise ValueError("invalid manifest path")
            if path.casefold().startswith(f"{MANIFEST}/{version}/".casefold()):
                return True
    return False


def submission_state(version, get=github):
    try:
        if not re.fullmatch(r"\d+\.\d+\.\d+", version):
            raise ValueError("version")
        versions = directory_versions(get(f"repos/{UPSTREAM}/contents/{MANIFEST}"))
        if version in versions:
            return "already_published"
        if pending(version, get):
            return "submission_pending"
    except FAILED_READ:
        return "submission_state_unknown"
    return "submit"


def prepare(version, api=github):
    state = submission_state(version, api)
    if state != "submit":
        return state, "not_checked", "not_checked"
    before, sync = synchronize(api)
    if sync in {"verified", "not_needed"}:
        # 調査や同期中に登録された同じ版や新しい申請も送信前に除外する。
        state = submission_state(version, api)
    else:
        state = {"blocked": "fork_not_safe", "failed": "fork_sync_failed",
                 "unverified": "fork_sync_unverified"}[sync]
    return state, before, sync


def update_error_codes(error):
    # gh が返す本文には機密情報が含まれ得るため、数値の終了コードと HTTP 状態だけを渡す。
    if not 1 <= error.returncode <= 255:
        return ()
    try:
        payload = json.loads(error.stdout or b"")
    except (ValueError, RecursionError):
        return (error.returncode,)
    status = str(payload.get("status")) if isinstance(payload, dict) else ""
    if re.fullmatch(r"[45][0-9]{2}", status):
        return error.returncode, int(status)
    return (error.returncode,)


def sync_report(version):
    codes = ()

    def request(path, *, fast_forward_to=None):
        nonlocal codes
        try:
            return github(path, fast_forward_to=fast_forward_to)
        except subprocess.CalledProcessError as error:
            if fast_forward_to is not None:
                codes = update_error_codes(error)
            raise

    result = prepare(version, request)
    return (*result, *codes)


if __name__ == "__main__":
    if sys.argv[2:] == ["--sync"]:
        print(*sync_report(sys.argv[1]))
    else:
        print(submission_state(sys.argv[1]))
