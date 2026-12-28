"""旧版の実測結果は、別のソースや新規の手動実行に転用できない。"""
import json
from pathlib import Path
import unittest

from postpublication_source_binding import REPOSITORY
from publication_jobs import verify_run
from publication_history import RECORDS

RECEIPT = Path(__file__).resolve().parents[2] / "evidence/v0.22.42-publication-jobs-40672472894.json"


class PublishedHistory(unittest.TestCase):
    def setUp(self):
        data = json.loads(RECEIPT.read_text())
        self.run_data = data["run"]
        for field in ("repository", "head_repository"):
            self.run_data[field]["full_name"] = REPOSITORY
        self.jobs = data["jobs"]
        self.source = data["run"]["head_sha"]

    def test_frozen_record_cannot_authorize_a_new_dispatch(self):
        run, jobs = self.run_data, [{"jobs": self.jobs}]
        verify_run(run, jobs, self.source, version="v0.22.42")
        for label in (None, "v0.22.47", "v0.22.53", "v0.22.54"):
            with self.subTest(version=label), self.assertRaises(ValueError):
                verify_run(run, jobs, self.source, version=label)
        for change in ({"id": run["id"]+1}, {"run_attempt": 2}, {"head_branch": "other"},
                       {"head_sha": "0"*40}, {"event": "pull_request"}):
            with self.subTest(change=change), self.assertRaises(ValueError):
                verify_run(run | change, jobs, self.source, version="v0.22.42")
        with self.assertRaises(ValueError):
            verify_run(run, jobs, "f"*40, self.source, version="v0.22.42")

    def test_archived_checks_and_real_publish_are_still_required(self):
        for job in self.jobs:
            if job["name"] in {"Publish Release", "Build Windows", "Build macOS", "Build Linux"}:
                with self.subTest(name=job["name"]), self.assertRaises(ValueError):
                    reduced = [other for other in self.jobs if other != job]
                    verify_run(self.run_data, [{"jobs": reduced}], self.source, version="v0.22.42")
        publish = next(job for job in self.jobs if job["name"] == "Publish Release")
        create = next(s for s in publish["steps"] if s["name"] == "Create or Update GitHub Release")
        create["conclusion"] = "skipped"
        with self.assertRaises(ValueError):
            verify_run(self.run_data, [{"jobs": self.jobs}], self.source, version="v0.22.42")

    def test_merged_pull_requests_cannot_be_read_as_direct_records(self):
        for version, record in RECORDS.items():
            if record.event == "pull_request":
                with self.subTest(version=version), self.assertRaises(ValueError):
                    record.binding(version)


if __name__ == "__main__":
    unittest.main()
