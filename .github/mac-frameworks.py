"""Write what the linker needs to build kage for a Mac on Linux.

kage reads the system's certificates through two macOS frameworks. Every Mac has them, but a Linux machine doesn't, and
Apple's SDK may not be copied onto one. The linker only wants to know which functions they have, so this lists the ones
that the Rust bindings declare. GitHub's own Macs are too often not free to wait for.
"""

import glob
import json
import os
import re
import subprocess
import sys

FRAMEWORKS = {"Security": "security-framework-sys", "CoreFoundation": "core-foundation-sys"}

out = sys.argv[1]
meta = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1"]))
crates = {p["name"]: os.path.dirname(p["manifest_path"]) for p in meta["packages"]}

for framework, crate in FRAMEWORKS.items():
    names = set()
    for path in glob.glob(f"{crates[crate]}/src/**/*.rs", recursive=True):
        with open(path) as f:
            source = f.read()
        for block in re.findall(r'extern "C" \{(.*?)\n\s*\}', source, re.S):
            names.update(re.findall(r"\bfn (\w+)", block))
            names.update(re.findall(r"\bstatic (?:mut )?(\w+)", block))
    folder = f"{out}/{framework}.framework"
    os.makedirs(folder, exist_ok=True)
    symbols = ", ".join(f"_{n}" for n in sorted(names))
    with open(f"{folder}/{framework}.tbd", "w") as f:
        f.write(
            "--- !tapi-tbd\n"
            "tbd-version: 4\n"
            "targets: [ x86_64-macos, arm64-macos ]\n"
            f"install-name: '/System/Library/Frameworks/{framework}.framework/Versions/A/{framework}'\n"
            "exports:\n"
            "  - targets: [ x86_64-macos, arm64-macos ]\n"
            f"    symbols: [ {symbols} ]\n"
            "...\n"
        )
