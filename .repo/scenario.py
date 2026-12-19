import sys

from evidence import run

PATHS = ("hoardling/", "tests/", "pyproject.toml", "uv.lock")
NODE = False
WORKLOAD = "Offline tests including Python startup"
SCENE = None


def install():
    run(sys.executable, "-m", "pip", "install", "uv==0.13.10")


def prepare(root):
    run("bash", "mise-tasks/setup", cwd=root)
    return [str(root / ".venv/bin/python"), "-m", "unittest", "discover", "-s", "tests"]
