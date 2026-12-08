"""Observable package contracts: pin enforcement and relocatable dependency closure."""
import hashlib
import json
import pathlib
import shutil
import subprocess
import tempfile
import unittest

from prepare import prepare
from verify import verify


class RuntimePackage(unittest.TestCase):
    def test_wrong_source_is_rejected_before_extraction(self):
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            (root / "archives").mkdir()
            (root / "archives/wayvnc.tar.gz").write_bytes(b"changed source archive")
            pin = {"wayvnc": {"commit": "a" * 40, "sha256": hashlib.sha256(b"original").hexdigest()}}
            (root / "sources.json").write_text(json.dumps(pin))
            with self.assertRaisesRegex(ValueError, "does not match"):
                prepare(root, root)
            self.assertFalse((root / "src").exists())

    @unittest.skipUnless(shutil.which("cc") and shutil.which("patchelf"), "needs ELF build tools")
    def test_relocated_runtime_works_and_missing_dependency_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            tree = root / "original"
            (tree / "bin").mkdir(parents=True)
            (tree / "lib").mkdir()
            (root / "library.c").write_text("int result(void) { return 0; }\n")
            (root / "main.c").write_text("int result(void); int main(void) { return result(); }\n")
            subprocess.run(["cc", "-shared", "-fPIC", str(root / "library.c"), "-Wl,-soname,libscreen.so", "-o", str(tree / "lib/libscreen.so")], check=True)
            subprocess.run(["cc", str(root / "main.c"), "-L" + str(tree / "lib"), "-lscreen", "-o", str(tree / "bin/wayvnc")], check=True)
            shutil.copy2(tree / "bin/wayvnc", tree / "bin/wayvncctl")
            for path in (tree / "bin").iterdir():
                subprocess.run(["patchelf", "--set-rpath", "$ORIGIN/../lib", str(path)], check=True)
            subprocess.run(["patchelf", "--set-rpath", "$ORIGIN", str(tree / "lib/libscreen.so")], check=True)
            moved = root / "moved"
            tree.rename(moved)
            verify(moved)
            (moved / "lib/libscreen.so").unlink()
            with self.assertRaisesRegex(ValueError, "unbundled library"):
                verify(moved)


if __name__ == "__main__":
    unittest.main()
