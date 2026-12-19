import json
import subprocess

PATHS = ("src/", "tests/", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml")
NODE = False
WORKLOAD = "Synthetic account comparisons including Rust process startup"
SCENE = None


def install():
    pass


def prepare(root):
    output = subprocess.check_output(
        [
            "cargo",
            "test",
            "--locked",
            "--no-default-features",
            "--test",
            "account",
            "--no-run",
            "--message-format=json",
        ],
        cwd=root,
        text=True,
    )
    (exe,) = [
        item["executable"]
        for item in map(json.loads, output.splitlines())
        if item.get("executable") and item["target"]["name"] == "account"
    ]
    return [exe]
