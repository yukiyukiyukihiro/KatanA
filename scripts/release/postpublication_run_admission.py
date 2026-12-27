"""Admit only successful product and publication jobs for a published source."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

from postpublication_source_binding import REPOSITORY, SourceBinding, validate_version, verify_tag_source
from publication_candidates import _api_json, _api_object, _newest_candidate, _pages, _pull_request_candidates
from publication_history import RECORDS
from publication_jobs import FULL_COMMIT_PATTERN, verify_run


def _source_binding_record(binding: SourceBinding) -> dict:
    return {
        "kind": binding.kind,
        "product_commit": binding.product_commit,
        "tag": binding.tag,
        "run_head_sha": binding.run_head_sha,
        "head_branch": binding.head_branch,
        "event": binding.event,
        "pull_request_number": binding.pull_request_number,
        "merged_at": binding.merged_at.isoformat() if binding.merged_at else None,
    }


def _write_new_output(output: Path, admitted: dict) -> None:
    serialized = json.dumps(admitted, ensure_ascii=False, indent=2) + "\n"
    # 出力証跡を既存ファイルやリンクで上書きしない。
    with output.open("x", encoding="utf-8") as stream:
        stream.write(serialized)


def admit(source: str, version: str, output: Path) -> tuple[int, int, str]:
    if not isinstance(output, Path):
        raise ValueError("output path must be a Path")
    if not isinstance(source, str) or not FULL_COMMIT_PATTERN.fullmatch(source):
        raise ValueError("full source commit is invalid")
    version = validate_version(version)
    verify_tag_source(_api_object(f"repos/{REPOSITORY}/commits/{version}"), source)
    record = RECORDS.get(version)
    if record is not None and record.branch == "master":
        newest = _api_object(f"repos/{REPOSITORY}/actions/runs/{record.run}")
        binding = record.binding(version)
    else:
        newest, binding = _newest_candidate(_pull_request_candidates(source, version))
    if record is not None:
        record.verify(source, newest)
    jobs_value = _api_json(
        f"repos/{REPOSITORY}/actions/runs/{newest['id']}/attempts/{newest['run_attempt']}/jobs?per_page=100"
    )
    admitted = verify_run(newest, _pages(jobs_value), source, binding.run_head_sha, version=version)
    admitted["source_binding"] = _source_binding_record(binding)
    _write_new_output(output, admitted)
    return newest["id"], newest["run_attempt"], source


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repository", required=True)
    parser.add_argument("--source", required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    if args.repository != REPOSITORY:
        parser.error(f"--repository must be exactly {REPOSITORY}")
    if not FULL_COMMIT_PATTERN.fullmatch(args.source):
        parser.error("--source must be a full lowercase 40-character commit")
    try:
        validate_version(args.version)
    except ValueError as error:
        parser.error(str(error))
    try:
        run_id, attempt, source = admit(args.source, args.version, args.output)
    except (RuntimeError, ValueError, OSError) as error:
        print(f"postpublication admission failed: {error}", file=sys.stderr)
        return 1
    print(f"{run_id}\t{attempt}\t{source}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
