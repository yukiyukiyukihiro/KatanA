"""申請に使う既存の WinGet フォークだけを非強制で更新する。"""

import re
import subprocess


UPSTREAM = "microsoft/winget-pkgs"
FORK = "yukiyukiyukihiro/winget-pkgs"
PUBLISHER_ID = 58550284
FORK_ID = 1206349262
UPSTREAM_ID = 197275551
BRANCH = "master"
FAILED_READ = (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError)


def validate_fork(api):
    # 改名・移管・同名リポジトリの作り直しで、別の提出先を書き換えない。
    user = api("user")
    if user["id"] != PUBLISHER_ID or user["login"] != FORK.split("/")[0]:
        raise ValueError("unexpected publisher")
    fork = api(f"repos/{FORK}")
    parent = fork["parent"]
    if (fork["fork"] is not True or fork["id"] != FORK_ID or fork["full_name"] != FORK
            or fork["owner"]["id"] != user["id"] or fork["owner"]["login"] != user["login"]
            or parent["id"] != UPSTREAM_ID or parent["full_name"] != UPSTREAM
            or fork["default_branch"] != BRANCH or parent["default_branch"] != BRANCH):
        raise ValueError("unexpected fork")


def commit_sha(ref):
    obj = ref["object"]
    if (ref["ref"] != f"refs/heads/{BRANCH}" or obj["type"] != "commit"
            or not re.fullmatch("[0-9a-f]{40}", obj["sha"])):
        raise ValueError("unexpected ref")
    return obj["sha"]


def tip(api, repo):
    return commit_sha(api(f"repos/{repo}/git/ref/heads/{BRANCH}"))


def inspect_fork(api):
    validate_fork(api)
    source, target = tip(api, UPSTREAM), tip(api, FORK)
    if source == target:
        return "synchronized", source
    # 移動するブランチ名ではなく、取得した両方のコミットを比較する。
    result = api(f"repos/{UPSTREAM}/compare/{source}...{target}?per_page=1")
    ahead, behind = result["ahead_by"], result["behind_by"]
    if (any(type(n) is not int or n < 0 for n in (ahead, behind))
            or not (ahead or behind) or result["base_commit"]["sha"] != source):
        raise ValueError("invalid comparison")
    status = "diverged" if ahead and behind else "ahead" if ahead else "behind"
    if result["status"] != status or (status == "behind" and result["merge_base_commit"]["sha"] != target):
        raise ValueError("inconsistent comparison")
    return status, source


def synchronize(api):
    try:
        status, expected = inspect_fork(api)
    except FAILED_READ:
        return "unknown", "blocked"
    if status == "synchronized":
        return status, "not_needed"
    if status != "behind":
        return status, "blocked"
    try:
        receipt = api(f"repos/{FORK}/git/refs/heads/{BRANCH}", fast_forward_to=expected)
    except FAILED_READ:
        return status, "failed"
    try:
        if commit_sha(receipt) == tip(api, FORK) == tip(api, UPSTREAM) == expected:
            return status, "verified"
    except FAILED_READ:
        return status, "unverified"
    return status, "unverified"
