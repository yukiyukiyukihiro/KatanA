"""手動公開を廃止する一方向の差分を、変更前後の Git オブジェクトで照合する。"""

import subprocess


WORKFLOW = ".github/workflows/build-and-release.yml"
READINESS = ".github/workflows/release-readiness.yml"
SPEC = "openspec/specs/release-verification/spec.md"

# 現行仕様の変更は公開経路の変更と不可分。後から検査を変更したり版を戻したりする用途に使わせない。
TRANSITION = {
    WORKFLOW: ("e021bb37697bbca6283c1a1831392f54dfd2e0cf", "9ccd06cd3c989498e229f7f0271e95c5436b2ee5"),
    READINESS: ("f715f41dc2be244e911a0cce2437b97adf4e784e", "4b3ba7cde1abbbc3e6057b84d9c73306463b3254"),
    SPEC: ("72bb64bcada6deac697031f54f63289617ecd4be", "0c31227a08c95b19dd910ad8597fc5e400bc7956"),
}


def transition_matches(changes):
    expected = {f":100644 100644 {old} {new} M\t{path}" for path, (old, new) in TRANSITION.items()}
    return len(changes) == len(expected) and set(changes) == expected


def isolated_transition(base, head):
    changes = subprocess.check_output(
        ["git", "diff", "--raw", "--no-abbrev", "--no-renames", base, head, "--"],
        text=True, timeout=30,
    )
    return transition_matches(changes.splitlines())


def preserved_archive(git, before, after):
    names = git("diff", "--name-only", "--no-renames", "-z", before, after, "--", "openspec")
    if not names:
        return True
    if names != SPEC.encode() + b"\0":
        return False
    # PR の全コミットは別途検証する。ここでも仕様の変更とワークフローの組を再照合する。
    changes = git("diff", "--raw", "--no-abbrev", "--no-renames", before, after, "--", *TRANSITION)
    return transition_matches(changes.decode().splitlines())
