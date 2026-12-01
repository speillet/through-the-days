"""One optional paid synthetic request through a debug app, never a real journal.

Run after building the debug bundle. OPENAI_API_KEY may be provided by the caller;
otherwise a hidden prompt is used. Neither the key nor the injected script is saved.
Refuses to overwrite any existing development Keychain item.
"""
import getpass
import json
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
APP = HERE.parents[2] / "target/debug/bundle/macos/Through the Days.app/Contents/MacOS/through-the-days"
ITEM = ["-s", "com.throughthedays.app.dev.ai", "-a", "openai-api-key"]


def main():
    probe = subprocess.run(["security", "find-generic-password", *ITEM], capture_output=True)
    if probe.returncode != 44:
        raise RuntimeError("An existing or inaccessible development Keychain item prevents this isolated test")
    key = os.environ.get("OPENAI_API_KEY") or getpass.getpass("Synthetic test API key (hidden): ")
    script = (HERE / "practice-analysis.js").read_text() + "\nrunJournalPracticeSmoke(" + json.dumps(key) + ");"
    key = ""
    with tempfile.TemporaryDirectory(prefix="ttd-live-practice-") as data:
        read_fd, write_fd = os.pipe()
        environment = os.environ.copy()
        environment.pop("OPENAI_API_KEY", None)
        environment.update(TTD_DATA_DIR=data, TTD_SMOKE_SCRIPT=f"/dev/fd/{read_fd}")
        try:
            process = subprocess.Popen([str(APP)], env=environment, pass_fds=(read_fd,), stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            os.close(read_fd)
            with os.fdopen(write_fd, "w") as stream:
                stream.write(script)
            script = ""
            output, _ = process.communicate(timeout=110)
            reports = [line for line in output.decode(errors="replace").splitlines() if line.startswith("TTD_SMOKE_REPORT ")]
            for report in reports:
                print(report)
            if process.returncode or not reports:
                raise RuntimeError("Native synthetic smoke failed; no credential output is printed")
            environment["TTD_SMOKE_SCRIPT"] = str(HERE / "practice-analysis-recover.js")
            recovered = subprocess.run([str(APP)], env=environment, capture_output=True, timeout=100)
            reports = [line for line in recovered.stdout.decode(errors="replace").splitlines() if line.startswith("TTD_SMOKE_REPORT ")]
            for report in reports:
                print(report)
            if recovered.returncode or not reports:
                raise RuntimeError("Native keyless practice reopen failed")
        finally:
            # Only a previously absent dev item may have been created by this test.
            subprocess.run(["security", "delete-generic-password", *ITEM], capture_output=True)
    print("Temporary synthetic journal and development test credential removed.")


if __name__ == "__main__":
    main()
