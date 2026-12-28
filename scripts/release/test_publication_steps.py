"""候補検査と実公開を区別する。"""
import importlib
import unittest

from publication_jobs import verify_run

fixtures = importlib.import_module("test-postpublication-run-admission")
run_record = fixtures.run_record
jobs_record = fixtures.jobs_record
SOURCE = fixtures.SOURCE


class PublicationSteps(unittest.TestCase):
    def test_all_steps_are_required_even_when_the_publish_job_succeeded(self):
        jobs = jobs_record()
        verify_run(run_record(), [{"jobs": jobs}], SOURCE)
        publish = next(job for job in jobs if job["name"] == "Publish Release")
        for step in publish["steps"]:
            for result in ("skipped", "failure"):
                with self.subTest(name=step["name"], result=result), self.assertRaises(ValueError):
                    step["conclusion"] = result
                    verify_run(run_record(), [{"jobs": jobs}], SOURCE)
            step["conclusion"] = "success"
        publish["steps"] = []
        with self.assertRaisesRegex(ValueError, "publication step"):
            verify_run(run_record(), [{"jobs": jobs}], SOURCE)

    def test_automatic_publication_excludes_generated_version_jobs(self):
        jobs = jobs_record()
        jobs.append(dict(jobs[0], id=99, name="Generate reviewed version", conclusion="skipped"))
        with self.assertRaisesRegex(ValueError, "version generation"):
            verify_run(run_record(), [{"jobs": jobs}], SOURCE)

    def test_published_54_requires_the_successful_attempt_and_merged_ci(self):
        source = "c3c123d2c1191fafe93ff4248baeb6121c46cc89"
        head = "b7aeba9a7777f5804a6a370ddd2098f8fe310680"
        run = dict(run_record(), id=52185298316, head_branch="release/v0.22.54", head_sha=head, run_attempt=7)
        jobs = [dict(job, run_attempt=7, head_sha=head) for job in jobs_record(run["id"])]
        jobs.append(dict(jobs[0], id=99, name="Generate reviewed version", conclusion="skipped"))
        publish = next(job for job in jobs if job["name"] == "Publish Release")
        publish["steps"][1]["name"] = "Create or Update GitHub Release"
        verify_run(run, [{"jobs": jobs}], source, head, version="v0.22.54")
        for name in ("Generate reviewed version", "Confirm merged source CI"):
            missing = [job for job in jobs if job["name"] != name]
            with self.subTest(name=name), self.assertRaises(ValueError):
                verify_run(run, [{"jobs": missing}], source, head, version="v0.22.54")
        for attempt in (6, 8):
            other = [dict(job, run_attempt=attempt) for job in jobs]
            with self.subTest(attempt=attempt), self.assertRaises(ValueError):
                verify_run(dict(run, run_attempt=attempt), [{"jobs": other}], source, head, version="v0.22.54")

    def test_published_53_uses_its_recorded_step_names_only(self):
        source = "0128e8cc8e6de8fdd8c5710e66459a3e32a516b0"
        head = "148c78d1d4b01ba3d5ebd0a90aaa919d2f782e2e"
        run = dict(run_record(), id=52055214641, head_branch="release/v0.22.53", head_sha=head, run_attempt=2)
        jobs = [dict(job, run_attempt=2, head_sha=head) for job in jobs_record(run["id"])]
        publish = next(job for job in jobs if job["name"] == "Publish Release")
        publish["steps"][1]["name"] = "Create or Update GitHub Release"
        jobs.append(dict(jobs[0], id=99, name="Generate reviewed version", conclusion="skipped"))
        verify_run(run, [{"jobs": jobs}], source, head, version="v0.22.53")
        for wrong in (dict(jobs[-1], conclusion="success"), dict(jobs[-1], status="running")):
            with self.assertRaisesRegex(ValueError, "version generation"):
                verify_run(run, [{"jobs": jobs[:-1] + [wrong]}], source, head, version="v0.22.53")


if __name__ == "__main__":
    unittest.main()
