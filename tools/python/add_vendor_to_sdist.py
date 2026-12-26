"""Add the checked copy of ricemath-core to the source package.

The root crate keeps vendor/ out of its package, but the [patch.crates-io] line of
ricemath-core needs the folder in the unpacked source package, at the same relative path.

usage: add_vendor_to_sdist.py <repository root> <folder with the .tar.gz>
"""

import gzip
import shutil
import sys
import tarfile
from pathlib import Path


def main() -> None:
    """Append the vendor folder to the archive named on the command line."""
    root = Path(sys.argv[1])
    out = Path(sys.argv[2])
    archive = next(out.glob("*.tar.gz"))
    top = archive.name[: -len(".tar.gz")]
    plain = archive.with_suffix("")
    with gzip.open(archive, "rb") as src, plain.open("wb") as dst:
        shutil.copyfileobj(src, dst)
    vendor = root / "vendor" / "generated" / "num-core"
    with tarfile.open(plain, "a") as tar:
        for path in sorted(vendor.rglob("*")):
            if path.is_file():
                tar.add(path, arcname=f"{top}/{path.relative_to(root).as_posix()}", recursive=False)
    with plain.open("rb") as src, gzip.open(archive, "wb") as dst:
        shutil.copyfileobj(src, dst)
    plain.unlink()


main()
