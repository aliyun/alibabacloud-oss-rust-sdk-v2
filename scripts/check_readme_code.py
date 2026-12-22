#!/usr/bin/env python3
"""Compile the Rust snippets of the README files.

Every ```rust fence in README.md and README_CN.md is written into a throwaway
crate that depends on this SDK by path, and checked with cargo. A program block
(one holding `fn main`) becomes a binary; any other block becomes the body of an
async function whose locals are the bindings the snippet refers to.
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
READMES = ["README.md", "README_CN.md"]
FENCE = re.compile(r"^```rust\s*\n(.*?)^```\s*$", re.DOTALL | re.MULTILINE)

# Bindings a fragment snippet may refer to.
PRELUDE_HEAD = """\
#![allow(dead_code, unused_variables)]

use alibabacloud_oss_v2::{client::Client, config::Config, models::GetObjectRequest};

async fn snippet() {
    let client = Client::new(&Config::default().with_region("cn-hangzhou")).unwrap();
    let request = GetObjectRequest::default();
"""

PRELUDE_TAIL = "\n}\n"


def rust_blocks(path):
    """The rust fences of `path`, in document order."""
    with open(path, encoding="utf-8") as handle:
        return FENCE.findall(handle.read())


def manifest(name, sdk_path):
    return (
        "[package]\n"
        f'name = "{name}"\nversion = "0.0.0"\nedition = "2021"\n\n'
        "[dependencies]\n"
        f'alibabacloud-oss-v2 = {{ path = "{sdk_path}" }}\n'
        'futures-util = "0.3"\n'
        'tokio = { version = "1", features = ["macros", "rt-multi-thread"] }\n'
    )


def build_crate(work, name, source, is_program):
    crate = os.path.join(work, name)
    src = os.path.join(crate, "src")
    os.makedirs(src)
    entry = "main.rs" if is_program else "lib.rs"
    body = source if is_program else PRELUDE_HEAD + source + PRELUDE_TAIL
    with open(os.path.join(src, entry), "w", encoding="utf-8") as handle:
        handle.write(body)
    with open(os.path.join(crate, "Cargo.toml"), "w", encoding="utf-8") as handle:
        handle.write(manifest(name, ROOT))
    return crate


def check(crate, target):
    shared = os.environ.get("CARGO_TARGET_DIR")
    env = dict(os.environ, CARGO_TARGET_DIR=shared or target)
    return subprocess.run(
        ["cargo", "check", "--quiet", "--manifest-path", os.path.join(crate, "Cargo.toml")],
        env=env,
    ).returncode


def main():
    work = tempfile.mkdtemp(prefix="oss-readme-snippets-")
    target = os.path.join(work, "target")
    failed, checked = [], 0
    try:
        for readme in READMES:
            for index, block in enumerate(rust_blocks(os.path.join(ROOT, readme)), start=1):
                name = f"{readme.removesuffix('.md').replace('_', '-').lower()}-{index}"
                crate = build_crate(work, name, block, "fn main" in block)
                print(f"checking {readme} block {index}", flush=True)
                checked += 1
                if check(crate, target) != 0:
                    failed.append(f"{readme} block {index}")
    finally:
        shutil.rmtree(work, ignore_errors=True)

    if failed:
        print(f"{' and '.join(failed)} did not compile", file=sys.stderr)
        return 1
    print(f"{checked} readme snippets compile")
    return 0


if __name__ == "__main__":
    sys.exit(main())
