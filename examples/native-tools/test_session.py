import hashlib
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import unittest

import session


def sha(data):
    return hashlib.sha256(data).hexdigest()


def fixture(tag=b"ANVL.release.v4!"):
    prefix = b"\x7fELFpad" + tag + b"\x01"
    slot = len(prefix)
    worker = b"\x7fELFworker"
    tail = (bytes(32) + struct.pack("<I", slot) + b"data" + worker +
            bytes(32) + struct.pack("<II", 4, len(worker)))
    parts = [prefix, tail[:len(tail)//2], tail[len(tail)//2:]]
    root = hashlib.sha256(b"ANVL.image.v3\0" + struct.pack("<QQ", slot + len(tail), slot))
    for part in parts:
        root.update(hashlib.sha256(part).digest())
    return prefix + root.digest() + tail[32:]


class SessionTests(unittest.TestCase):
    def test_valid_checksum_does_not_admit_a_pre_panic_rows_template(self):
        with self.assertRaises(ValueError):
            session.split(fixture(b"ANVL.release.v3!"))

    @unittest.skipUnless(os.environ.get("ANVL_NATIVE_TOOLS"), "requires a freshly built Linux archive")
    def test_native_session_checks_outcomes_and_rejects_worker_substitution(self):
        folder = Path(os.environ["ANVL_NATIVE_TOOLS"]).resolve()
        # The local build is the trust anchor only in this integration test.
        pin = sha((folder / "SHA256SUMS").read_bytes())
        with session.installed(folder, pin, ["anvl-wc", "anvl-calc"]) as apps:
            wc = apps["anvl-wc"]

            def run(app, *args):
                return subprocess.run([app, *args], timeout=15, capture_output=True,
                                      env={"PATH": "/no-toolchain", "LC_ALL": "C"})

            ok = run(wc, "--", "é 🙂")
            self.assertEqual((ok.returncode, ok.stdout, ok.stderr),
                             (0, b"Counts { bytes: 7, scalars: 3, words: 2 }\n", b""))
            for args in [("--unknown",), ("--", "x" * 65537)]:
                result = run(wc, *args)
                self.assertEqual((result.returncode, result.stdout), (1, b""))
                self.assertEqual(result.stderr, run(folder / "anvl-wc", *args).stderr)
            calc = run(apps["anvl-calc"], "--unwrap", "--", "7/0")
            self.assertEqual((calc.returncode, calc.stdout), (1, b""))
            self.assertIn(b"DivideByZero", calc.stderr)
            # Change only our own test session's worker descriptor, keeping
            # both files fully sealed. Admission must fail before the handshake.
            def worker(path):
                return struct.unpack_from("<I", path.read_bytes(), -52)[0]

            os.dup2(worker(apps["anvl-calc"]), worker(wc), inheritable=False)
            rejected = run(wc, "--", "ok")
            self.assertEqual((rejected.returncode, rejected.stdout), (1, b""))
            self.assertIn(b"standalone admission failed", rejected.stderr)

    def test_image_binding_includes_launcher_metadata_worker_and_lengths(self):
        good = fixture()
        payload, worker, footer = session.split(good)
        self.assertEqual((payload, worker, footer), (b"data", b"\x7fELFworker", good[-40:]))
        for i in range(len(good)):
            changed = bytearray(good)
            changed[i] ^= 1
            with self.assertRaises(ValueError, msg=f"offset {i}"):
                session.split(bytes(changed))

    @unittest.skipUnless(hasattr(os, "memfd_create"), "Linux seals")
    def test_authenticate_before_use_then_hold_immutable_copies(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            image = fixture()
            (folder / "anvl-test").write_bytes(image)
            (folder / "session-template").write_bytes(b"template")
            manifest = (f"{sha(image)}  anvl-test\n{sha(b'template')}  session-template\n").encode()
            (folder / "SHA256SUMS").write_bytes(manifest)
            with self.assertRaisesRegex(ValueError, "SHA256SUMS"), session.installed(folder, "0"*64, ["anvl-test"]):
                pass
            with session.installed(folder, sha(manifest), ["anvl-test"]) as commands:
                launcher = commands["anvl-test"]
                data = launcher.read_bytes()
                self.assertTrue(data.startswith(b"templatedata"))
                pid, fd = struct.unpack_from("<II", data, len(data) - 56)
                worker = Path(f"/proc/{pid}/fd/{fd}")
                (folder / "anvl-test").write_bytes(b"changed")
                self.assertEqual(worker.read_bytes(), b"\x7fELFworker")
                for path in [launcher, worker]:
                    with self.assertRaises(OSError):
                        path.write_bytes(b"x")
                    with self.assertRaises(OSError):
                        os.truncate(path, 0)
            self.assertFalse(launcher.exists())
            with self.assertRaisesRegex(ValueError, "anvl-test"), session.installed(folder, sha(manifest), ["anvl-test"]):
                pass
