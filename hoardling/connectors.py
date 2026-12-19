from collections.abc import Iterator
from contextlib import contextmanager
from hashlib import sha256
from io import BytesIO
from pathlib import Path
from tarfile import open as open_tar
from tempfile import TemporaryDirectory

from woob.core import WoobBase

ROOT = Path(__file__).resolve().parents[1]


def unpack(destination: Path, cache: Path) -> None:
    for line in (ROOT / "archives.sha256").read_text().splitlines():
        digest, name = line.split()
        if name.endswith(".tar.gz"):
            data = (cache / name).read_bytes()
            if sha256(data).hexdigest() != digest:
                raise ValueError("Unexpected connector archive")
            with open_tar(fileobj=BytesIO(data), mode="r:gz") as archive:
                files = [
                    f
                    for f in archive
                    if f.isfile() and f.name.endswith((".py", "/requirements.txt"))
                ]
                archive.extractall(destination, members=files, filter="data")


@contextmanager
def connectors() -> Iterator[WoobBase]:
    with TemporaryDirectory() as temp:
        unpack(Path(temp), ROOT / ".connectors")
        core = WoobBase(modules_path=temp)
        try:
            yield core
        finally:
            core.deinit()
