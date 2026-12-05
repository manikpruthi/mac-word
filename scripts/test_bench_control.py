"""Benign script entry-point tests with simulated process and control replies."""
import contextlib
import importlib.util
import io
import json
import plistlib
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import MagicMock, patch

import bench_control


def script(name):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class BenchTests(unittest.TestCase):
    def test_foreground_cleanup(self):
        fg = script("bench-foreground")
        for failed_launch in [True, False]:
            with self.subTest(failed_launch=failed_launch), tempfile.TemporaryDirectory() as folder:
                contents = Path(folder) / "Contents"
                contents.mkdir()
                (contents / "Info.plist").write_bytes(plistlib.dumps({"CFBundleExecutable": "test-app"}))
                profiles = []
                process = MagicMock()
                process.poll.return_value = None

                def launch(args, env):
                    profile = Path(env["MACWORD_PROFILE_DIR"])
                    profiles.append(profile)
                    if failed_launch:
                        raise FileNotFoundError("mocked launch")
                    (profile / "control-key.local-7998").write_text("fixture")
                    return process

                with patch.object(sys, "argv", ["bench-foreground", folder]), patch.object(fg.subprocess, "Popen", launch), \
                     patch.object(fg, "send", side_effect=PermissionError("mocked handshake")), self.assertRaises(OSError):
                    fg.main()
                self.assertFalse(profiles[0].exists())
                if not failed_launch:
                    process.terminate.assert_called_once()
                    process.wait.assert_called_once()

    def test_memory_first_frame_and_auth_refusal(self):
        memory = script("bench-memory")
        for accepted in [True, False]:
            with self.subTest(accepted=accepted), tempfile.TemporaryDirectory() as folder:
                (Path(folder) / "control-key.local-7991").write_text("fixture")
                process = MagicMock()
                process.poll.return_value = None
                methods = []
                stream = MagicMock()
                def reply():
                    request = json.loads(stream.write.call_args.args[0])
                    methods.append(request["method"])
                    return json.dumps({"ok": accepted, "result": {}})
                stream.readline.side_effect = reply
                sock = MagicMock()
                sock.__enter__.return_value.makefile.return_value.__enter__.return_value = stream
                output = io.StringIO()
                with patch.object(sys, "argv", ["bench-memory", "fixture", "--profile=" + folder]), \
                     patch.object(memory.subprocess, "Popen", return_value=process), \
                     patch.object(memory.subprocess, "check_output", return_value=b"1024"), \
                     patch.object(memory.subprocess, "run", return_value=MagicMock(stdout="")), \
                     patch.object(bench_control.socket, "create_connection", return_value=sock), \
                     patch.object(memory.time, "sleep"), contextlib.redirect_stdout(output):
                    self.assertEqual(memory.main(), 0 if accepted else 1)
                self.assertEqual(methods, ["auth", "ui.inspect", "auth", "app.quit"] if accepted else ["auth"])
                self.assertIn("first frame:" if accepted else "authentication failed", output.getvalue())


if __name__ == "__main__":
    unittest.main()
