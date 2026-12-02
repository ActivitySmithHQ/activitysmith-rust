#!/usr/bin/env python3
"""Compile every Rust example in activitysmith/README.md.

The examples leave out the async function around them, so doctests can't compile them.
"""

import pathlib
import re
import subprocess
import sys

root = pathlib.Path(__file__).resolve().parent.parent
readme = (root / "activitysmith/README.md").read_text()
blocks = re.findall(r"^```rust\n(.*?)^```", readme, flags=re.M | re.S)
if not blocks:
    sys.exit("no Rust examples found")

parts = ["#![allow(missing_docs, unused, clippy::all)]\n"]
for number, block in enumerate(blocks):
    if "fn main" in block:
        block = block.replace("#[tokio::main]\n", "")
        parts.append(f"mod example_{number} {{\n{block}}}\n")
    else:
        imports = "" if block.startswith("use activitysmith::*;") else (
            "use activitysmith::*;\nuse serde_json::json;\n"
        )
        parts.append(
            f"async fn example_{number}(activitysmith: activitysmith::ActivitySmith)"
            " -> std::result::Result<(), Box<dyn std::error::Error>> {\n"
            f"{imports}{block}Ok(())\n}}\n"
        )
parts.append("fn main() {}\n")

example = root / "activitysmith/examples/readme_check.rs"
example.parent.mkdir(exist_ok=True)
example.write_text("".join(parts))
try:
    command = ["cargo", "check", "-p", "activitysmith", "--example", "readme_check"]
    result = subprocess.run(command, cwd=root)
finally:
    example.unlink()
    example.parent.rmdir()
if result.returncode == 0:
    print(f"{len(blocks)} README examples compile")
sys.exit(result.returncode)
