"""Optional fork QA. Exercise the host's Wayland listener over a private Linux socketpair."""
import os
from pathlib import Path
import platform
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tools" / "wayland-protocol"
CASE = "native::pointer::protocol::private_queue_keyboard_and_disconnect"
PACKAGES = ["wayland-client >= 1.20", "wayland-server >= 1.20", "xkbcommon"]


def prepare_source(directory):
    """Inject only the private connection and a handle for local registry cleanup."""
    src = directory / "src"
    shutil.copytree(ROOT / "crates" / "host" / "src", src)
    pointer = src / "native" / "pointer.rs"
    code = pointer.read_text(encoding="utf-8")
    display = "let display = find_display(interface).ok_or(NO_WAYLAND)? as Proxy;"
    listen = "w.listen(registry, REGISTRY);"
    if code.count(display) != 1 or code.count(listen) != 1:
        raise RuntimeError("Wayland setup changed, review the test fixture")
    code = code.replace(display, "let display = protocol::qa_open();")
    code = code.replace(listen, listen + "\n        protocol::REGISTRY_PROXY.store(registry, Relaxed);")
    pointer.write_text(code + '\n#[path = "protocol.rs"]\nmod protocol;\n', encoding="utf-8")
    shutil.copyfile(FIXTURE / "protocol.rs", pointer.with_name("protocol.rs"))
    return src / "lib.rs"


def run(argv, timeout=60):
    # Keep the private peer and any compiler children in their own process group.
    env = os.environ.copy()
    for name in ("DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "WAYLAND_DEBUG"):
        env.pop(name, None)
    with subprocess.Popen(argv, env=env, cwd=ROOT, start_new_session=True,
                          stdout=subprocess.PIPE, text=True) as proc:
        try:
            output, _ = proc.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            proc.communicate()
            raise
        if proc.returncode:
            if output:
                print(output, flush=True)
            raise subprocess.CalledProcessError(proc.returncode, argv, output)
        return output


class WaylandProtocol(unittest.TestCase):
    def skip_protocol(self, why):
        print(f"Wayland protocol SKIP - {why}", flush=True)
        self.skipTest(why)

    def test_private_queue(self):
        if sys.platform != "linux" or platform.machine() != "x86_64":
            self.skip_protocol("requires x86_64 Linux")
        missing = [tool for tool in ("rustc", "cc", "pkg-config") if not shutil.which(tool)]
        if missing:
            self.skip_protocol("missing " + ", ".join(missing))
        try:
            run(["pkg-config", "--exists", *PACKAGES])
        except subprocess.CalledProcessError:
            self.skip_protocol("requires " + " and ".join(PACKAGES) + " development files")
        flags = shlex.split(run(["pkg-config", "--cflags", *PACKAGES]))
        libs = shlex.split(run(["pkg-config", "--libs", *PACKAGES]))
        with tempfile.TemporaryDirectory(prefix="truekeys-wayland-") as folder:
            temp = Path(folder)
            obj = temp / "compositor.o"
            exe = temp / "listener"
            run(["cc", "-std=c11", "-Wall", "-Wextra", *flags, "-UNDEBUG",
                 "-c", FIXTURE / "compositor.c", "-o", obj])
            run(["rustc", "--edition=2021", "--test", "--target", "x86_64-unknown-linux-gnu",
                 prepare_source(temp), "-o", exe, f"-Clink-arg={obj}",
                 *(f"-Clink-arg={flag}" for flag in libs)])
            result = run([exe, "--exact", CASE, "--test-threads=1", "--nocapture"], timeout=10)
            print(result, flush=True)
            self.assertIn("1 passed; 0 failed;", result)


if __name__ == "__main__":
    unittest.main()
