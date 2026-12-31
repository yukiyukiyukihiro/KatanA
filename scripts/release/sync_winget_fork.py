"""公開時と同じ検証を通し、WinGet フォークの同期だけを実行する。"""

import json
import os
from pathlib import Path
import subprocess

from winget_fork import BRANCH, FORK, UPSTREAM, commit_sha, synchronize
from winget_submission import github, update_error_codes


def sync_only():
    report = {}
    refs = {}

    def request(path, *, fast_forward_to=None):
        try:
            data = github(path, fast_forward_to=fast_forward_to)
        except subprocess.CalledProcessError as error:
            report.update(zip(("exit_code", "http_status"), update_error_codes(error)))
            raise
        except subprocess.TimeoutExpired:
            report["timeout"] = True
            raise

        # 更新応答の不備は事後確認に属する。観測のために共通処理より先に検証しない。
        if fast_forward_to is not None:
            refs["receipt"] = data
        elif path == f"repos/{UPSTREAM}/git/ref/heads/{BRANCH}":
            refs["upstream_after" if "receipt" in refs else "target"] = data
        elif path == f"repos/{FORK}/git/ref/heads/{BRANCH}":
            refs["fork_after" if "receipt" in refs else "before"] = data
        elif path.startswith(f"repos/{UPSTREAM}/compare/") and isinstance(data, dict):
            for key in ("ahead", "behind"):
                count = data.get(key + "_by")
                if type(count) is int and count >= 0:
                    report[key] = count
        return data

    if not os.environ.get("WINGET_GH_TOKEN", "").strip():
        return {"status": "missing_token", "result": "blocked"}
    report["status"], report["result"] = synchronize(request)
    for name, data in refs.items():
        try:
            report[name] = commit_sha(data)
        except (KeyError, TypeError, ValueError):
            # 不正な応答は共通処理で失敗済み。本文や未検証の値は証跡に残さない。
            continue
    return report


def main():
    path = Path(os.environ["RUNNER_TEMP"]) / "winget-fork-sync.json"
    report = sync_only()
    record = json.dumps(report, sort_keys=True)
    path.write_text(record + "\n", encoding="utf-8")
    print(record)
    return 0 if report["result"] in {"verified", "not_needed"} else 1


if __name__ == "__main__":
    raise SystemExit(main())
