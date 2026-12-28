"""生成ジョブが完了する前に、転送結果と GitHub の登録内容を照合する。"""

from datetime import datetime, timezone
import os
import re
import time

from document_host_io import integer, moment, require, sha
from postpublication_source_binding import REPOSITORY
from publication_candidates import _api_object


def verify(page, env):
    require(page["total_count"] == 1 and len(page["artifacts"]) == 1, "missing or duplicate release artifact")
    item = page["artifacts"][0]
    require(str(integer(item["id"], "artifact ID", minimum=1)) == env["UPLOAD_ID"]
            and item["name"] == env["UPLOAD_NAME"], "upload result differs from the registered artifact")
    integer(item["size_in_bytes"], "artifact size", minimum=1)
    digest = sha(env["UPLOAD_DIGEST"].removeprefix("sha256:"), "uploaded archive")
    require(item["digest"] == "sha256:" + digest and item["expired"] is False, "expired or altered artifact")
    run = item["workflow_run"]
    require(str(integer(run["id"], "run", minimum=1)) == env["GITHUB_RUN_ID"]
            and run["repository_id"] == run["head_repository_id"] == int(env["GITHUB_REPOSITORY_ID"])
            and run["head_sha"] == env["RELEASE_HEAD_SHA"], "artifact belongs to another producer")
    return moment(item["created_at"], "artifact registration")


def confirm(env, fetch=_api_object):
    name = env["UPLOAD_NAME"]
    require(env["GITHUB_REPOSITORY"] == REPOSITORY and env["GITHUB_RUN_ID"].isdecimal()
            and re.fullmatch(r"artifacts-(identity-)?(linux|macos|windows)", name), "unexpected artifact source")
    endpoint = f"repos/{REPOSITORY}/actions/runs/{env['GITHUB_RUN_ID']}/artifacts?name={name}"
    # 登録の反映を待ち、再利用時の実行区間や重複判定には許容幅を加えない。
    deadline = time.monotonic() + 30
    while True:
        page = fetch(endpoint)
        if page["total_count"] != 0 or page["artifacts"]:
            created = verify(page, env)
            if created <= datetime.now(timezone.utc):
                print(f"Confirmed {name} id={env['UPLOAD_ID']} digest={env['UPLOAD_DIGEST']} at {created}")
                return
        require(time.monotonic() < deadline, "artifact registration could not be confirmed during upload")
        time.sleep(1)


if __name__ == "__main__":
    confirm(os.environ)
