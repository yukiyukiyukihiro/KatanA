import unittest

from artifact_bytes import ArtifactIdentityError
from portable_dmg import _members, _target_paths


def listing(*entries):
    return "\n".join(f"Path = {path}\nMode = {mode}" for path, mode in entries).encode()


ROOT = "KatanA Desktop 0.22.53/"
PARENTS = (
    (ROOT[:-1], "drwxr-xr-x"),
    (ROOT + "KatanA Desktop.app", "drwxr-xr-x"),
    (ROOT + "KatanA Desktop.app/Contents", "drwxr-xr-x"),
    (ROOT + "KatanA Desktop.app/Contents/MacOS", "drwxr-xr-x"),
)
TARGETS = (
    (ROOT + "KatanA Desktop.app/Contents/MacOS/KatanA", "-rwxr-xr-x"),
    (ROOT + "KatanA Desktop.app/Contents/MacOS/kdv-office-worker", "-rwxr-xr-x"),
)


class PortableDmgListingTests(unittest.TestCase):
    def test_accepts_two_regular_executables_and_directory_parents(self):
        members = _members(listing(*PARENTS, *TARGETS))
        self.assertEqual(set(_target_paths(members)), {"KatanA", "kdv-office-worker"})

    def test_rejects_duplicate_target(self):
        with self.assertRaises(ArtifactIdentityError):
            _members(listing(*PARENTS, TARGETS[0], TARGETS[0], TARGETS[1]))

    def test_rejects_symlink_parent(self):
        for i, (name, _) in enumerate(PARENTS):
            parents = list(PARENTS)
            parents[i] = (name, "lrwxr-xr-x")
            with self.subTest(name=name), self.assertRaises(ArtifactIdentityError):
                _target_paths(_members(listing(*parents, *TARGETS)))

    def test_rejects_missing_or_invalid_mode(self):
        for entries in (
            (*PARENTS, TARGETS[0]),
            (*PARENTS, (TARGETS[0][0], "-rwxr-x"), TARGETS[1]),
            (*PARENTS, (TARGETS[0][0], "-rw-r--r--"), TARGETS[1]),
        ):
            with self.subTest(entries=entries), self.assertRaises(ArtifactIdentityError):
                members = _members(listing(*entries))
                _target_paths(members)


if __name__ == "__main__":
    unittest.main()
