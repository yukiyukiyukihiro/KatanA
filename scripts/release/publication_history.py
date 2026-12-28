"""過去に公開済みの成果物だけを、当時のタグ、実行、検査項目で再検証する。"""
from dataclasses import dataclass

from postpublication_source_binding import SourceBinding


@dataclass(frozen=True)
class Record:
    source: str
    run: int
    attempt: int
    branch: str
    head: str

    @property
    def event(self):
        return "workflow_dispatch" if self.branch == "master" else "pull_request"

    def verify(self, source, run):
        identity = (run.get("id"), run.get("run_attempt"), run.get("head_branch"),
                    run.get("head_sha"), run.get("event"))
        if source != self.source or identity != (self.run, self.attempt, self.branch, self.head, self.event):
            raise ValueError("archived publication identity changed")

    def binding(self, version):
        if self.branch != "master" or self.head != self.source:
            raise ValueError("a merged pull request must be verified separately")
        return SourceBinding("archived_publication", self.source, version, self.head, self.branch, self.event)


# 新規の実行や再試行を採用しない。PR 経由の記録は通常のマージ検査も通す。
RECORDS = {
    "v0.22.42": Record("8c89a1544e9ac693d5ba388792a843baa55c9363", 40672472894, 1,
                         "master", "8c89a1544e9ac693d5ba388792a843baa55c9363"),
    "v0.22.43": Record("0d139094a39887a7a5657ecdd63f53a6db012fde", 40881935779, 1,
                         "release/v0.22.43-dependency-refresh", "95ce239cab09b5c9991af2c7daec507395f42b72"),
    "v0.22.44": Record("20bf151f40165084c8748b4cca8c7ab54ff6bdf2", 41002934022, 1,
                         "release/v0.22.44", "b70d05bf751e79d216c1897dceb40730ed4987a5"),
    "v0.22.45": Record("6bb5a5b0ccc455d10a2b162050cd4a7088382fe1", 41207347968, 1,
                         "release/v0.22.45", "c6864bc8c7fda05fc4a9c2d6eab7ca2fddd98fb0"),
    "v0.22.46": Record("e5360a39ecac101130b1b3ae34b91da249d42377", 41305568486, 1,
                         "release/v0.22.46", "f448bdae083483faa466136ffdcb168541ed1e0e"),
    "v0.22.47": Record("6dabe8531e2b340630887967b63206b59ebc6de3", 41531951434, 1,
                         "master", "6dabe8531e2b340630887967b63206b59ebc6de3"),
    "v0.22.48": Record("c5ffbe785fbbfe93ca13f32b6757826dba8761c1", 47090067353, 1,
                         "master", "c5ffbe785fbbfe93ca13f32b6757826dba8761c1"),
    "v0.22.49": Record("a9608ec8a6c265b438eabfc49bc2f20c8a759ecc", 47498932349, 1,
                         "release/v0.22.49", "35236abb477a7d63e41360dd7bbb889025b1b57d"),
    "v0.22.50": Record("3fe40f42956e18f6458d787671f4d05a6c09de24", 47815913438, 11,
                         "release/v0.22.50-krr-0425", "aa45ac68cdafbd288469fc2801bd9713c310f3be"),
    "v0.22.51": Record("54eed55a96b4dea76bbfad45c4c99a3d954744c2", 50720118683, 1,
                         "master", "54eed55a96b4dea76bbfad45c4c99a3d954744c2"),
    "v0.22.52": Record("cf8c2f884cec2f3a466187f2ba3227de73722e46", 51210156735, 4,
                         "release/v0.22.52", "3ee8c79cfd986a3d3c553e332999e07cf68c9908"),
    "v0.22.53": Record("0128e8cc8e6de8fdd8c5710e66459a3e32a516b0", 52055214641, 2,
                         "release/v0.22.53", "148c78d1d4b01ba3d5ebd0a90aaa919d2f782e2e"),
    "v0.22.54": Record("c3c123d2c1191fafe93ff4248baeb6121c46cc89", 52185298316, 7,
                         "release/v0.22.54", "b7aeba9a7777f5804a6a370ddd2098f8fe310680"),
}

# 版生成ジョブを含む期間は、マージ元の CI も公開の必須条件だった。
MERGED_CI_RELEASES = frozenset({"v0.22.52", "v0.22.53", "v0.22.54"})


def publication_steps(version, jobs):
    if version not in RECORDS:
        raise ValueError("unknown publication record")
    labels = ["Create or Update GitHub Release", "Attest Artifacts"]
    if version == "v0.22.42":
        labels.insert(0, "Verify downloaded publication executable identities")
    elif version not in {"v0.22.43", "v0.22.44"}:
        labels.insert(0, "Verify generated publication identities")
    generated = jobs.get("Generate reviewed version")
    if version in MERGED_CI_RELEASES:
        if (generated is None or generated.get("status") != "completed"
                or generated.get("conclusion") != "skipped"):
            raise ValueError("unexpected version generation job")
    elif generated is not None or "Confirm merged source CI" in jobs:
        raise ValueError("unexpected job in archived publication")
    return labels
