"""登録した配布物と転送結果の取り違えを拒否する。"""

from copy import deepcopy
import unittest

from postpublication_source_binding import REPOSITORY
from verify_upload import confirm, verify


class UploadChecks(unittest.TestCase):
    def setUp(self):
        self.env = dict(UPLOAD_ID="5", GITHUB_RUN_ID="6", GITHUB_REPOSITORY_ID="7", RELEASE_HEAD_SHA="1" * 40,
                        UPLOAD_NAME="artifacts-identity-macos", UPLOAD_DIGEST="a" * 64, GITHUB_REPOSITORY=REPOSITORY)
        run = dict(id=6, head_sha="1" * 40, repository_id=7, head_repository_id=7)
        self.item = dict(id=5, name=self.env["UPLOAD_NAME"], workflow_run=run, size_in_bytes=957,
                         digest="sha256:" + "a" * 64, expired=False, created_at="2026-01-01T00:00:01Z")
        self.page = dict(total_count=1, artifacts=[self.item])

    def test_registered_upload_and_run_filter(self):
        def fetch(endpoint):
            self.assertEqual(endpoint, f"repos/{REPOSITORY}/actions/runs/6/artifacts?name=artifacts-identity-macos")
            return self.page

        confirm(self.env, fetch)
        self.assertEqual(verify(self.page, self.env).second, 1)

    def test_reject_missing_duplicate_or_altered(self):
        for count in (0, 2):
            with self.subTest(count=count), self.assertRaises(ValueError):
                verify(dict(total_count=count, artifacts=[self.item] * count), self.env)
        for key, value in dict(id=4, name="artifacts-linux", expired=True, digest="sha256:" + "b" * 64,
                               size_in_bytes=0, created_at="invalid").items():
            with self.subTest(key=key), self.assertRaises(ValueError):
                verify(dict(total_count=1, artifacts=[dict(self.item, **{key: value})]), self.env)

    def test_reject_other_producer(self):
        for key, value in dict(id=1, repository_id=2, head_repository_id=8, head_sha="0" * 40).items():
            page = deepcopy(self.page)
            page["artifacts"][0]["workflow_run"][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                verify(page, self.env)


if __name__ == "__main__":
    unittest.main()
