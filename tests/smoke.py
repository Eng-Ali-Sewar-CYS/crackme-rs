"""Exercise the release binary's command-line behavior."""
import subprocess
import sys
from pathlib import Path

binary = Path(sys.argv[1]).resolve()

def run(*args):
    return subprocess.run([str(binary), *args], capture_output=True, text=True, timeout=10)

hint = run("--hint")
assert hint.returncode == 0 and "A=0" in hint.stdout
valid = run("KMWJ-Z3P1-BSBB-8UEM")
assert valid.returncode == 0 and "final mix OK" in valid.stdout
invalid = run("AAAA-AAAA-AAAA-AAAA")
assert invalid.returncode == 1 and "ACCESS DENIED" in invalid.stdout
print("PASS: hint, valid challenge key, invalid key rejection")
