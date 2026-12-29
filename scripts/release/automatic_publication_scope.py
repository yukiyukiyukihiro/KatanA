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


AUTOMATIC_BRANCH = "release/ci-maintenance-automatic-publish"
LINUX_PUBLISHER = "2d8a7285f86447df41ed75c4c5a71d2713f4d287"
RUNNERS = {WORKFLOW: (TRANSITION[WORKFLOW][1], LINUX_PUBLISHER)}
COMBINED = {**TRANSITION, WORKFLOW: (TRANSITION[WORKFLOW][0], LINUX_PUBLISHER)}


def transition_matches(changes, expected_blobs=TRANSITION):
    expected = {f":100644 100644 {old} {new} M\t{path}" for path, (old, new) in expected_blobs.items()}
    return len(changes) == len(expected) and set(changes) == expected


def isolated_transition(base, head, expected=TRANSITION):
    changes = subprocess.check_output(
        ["git", "diff", "--raw", "--no-abbrev", "--no-renames", base, head, "--"],
        text=True, timeout=30,
    )
    return transition_matches(changes.splitlines(), expected)


def preserved_archive(git, before, after):
    names = git("diff", "--name-only", "--no-renames", "-z", before, after, "--", "openspec")
    if not names:
        return True
    if names != SPEC.encode() + b"\0":
        # 保管後にマージされた計画だけを、当時の基準版で再照合する。
        from openspec_plan_scope import plans_only
        return plans_only(git, before, after)
    # PR の全コミットは別途検証する。ここでも仕様の変更とワークフローの組を再照合する。
    changes = git("diff", "--raw", "--no-abbrev", "--no-renames", before, after, "--", *TRANSITION)
    rows = changes.decode().splitlines()
    return transition_matches(rows) or transition_matches(rows, COMBINED)


def publication_transition(before, after, phase, repo, branch):
    if repo["id"] == 1181564363 and repo["owner"]["id"] == 58550284:
        if phase == 0 and isolated_transition(before, after):
            return 1
        if phase == 1 and branch == AUTOMATIC_BRANCH and isolated_transition(before, after, RUNNERS):
            return 2
    raise ValueError("maintenance cannot change publication inputs or archived records")


def synchronized_history(git, base, head):
    """先行した製品版の取り込みで、元の変更が一バイトも変わらないことを確かめる。"""
    commits = git("rev-list", "--first-parent", "--reverse", f"{base}..{head['sha']}").decode().split()
    history = [(c, git("rev-list", "--parents", "-1", c).decode().split()[1:]) for c in commits]
    merges = [(c, parents) for c, parents in history if len(parents) != 1]
    if not merges:
        return base, history, None
    if len(merges) != 1 or head["ref"] != AUTOMATIC_BRANCH:
        raise ValueError("unexpected maintenance merge")
    sync, parents = merges[0]
    if len(parents) != 2 or parents[1] != base:
        raise ValueError("only the exact PR base may be synchronized")
    bases = git("merge-base", "--all", parents[0], base).decode().split()
    if len(bases) != 1 or bases[0] in parents:
        raise ValueError("expected a unique earlier branch point")

    def delta(start, end):
        return git("diff", "--raw", "--no-abbrev", "--no-renames", "-z", start, end, "--")

    if delta(bases[0], parents[0]) != delta(base, sync):
        raise ValueError("base synchronization changed the submitted patch")
    return bases[0], history, sync
