#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/09 17:11:00.467176
Revised: 2026/12/09 17:11:00.467176

Renders assets/icon/claudemeter.svg into the PNGs and the Windows .ico the builds use.

Needs Inkscape on PATH and Pillow. Run from anywhere: `python packaging/icon/render.py`.
"""

import logging
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

LOG = logging.getLogger("claudemeter.icon")
ICON_DIR = Path(__file__).resolve().parents[2] / "assets" / "icon"
SOURCE = ICON_DIR / "claudemeter.svg"
PNG_SIZES = (256, 512)
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 128, 256)


def render_png(size: int, target: Path) -> None:
    """Draws the SVG at `size` pixels square with Inkscape."""
    inkscape = shutil.which("inkscape")
    if inkscape is None:
        raise RuntimeError("Inkscape is not on PATH")
    command = [
        inkscape,
        str(SOURCE),
        "--export-type=png",
        f"--export-filename={target}",
        f"--export-width={size}",
    ]
    subprocess.run(command, check=True, capture_output=True)


def main() -> int:
    logging.basicConfig(
        level=logging.INFO, format="%(levelname)s %(name)s: %(message)s"
    )
    for size in PNG_SIZES:
        render_png(size, ICON_DIR / f"claudemeter-{size}.png")
        LOG.info("wrote claudemeter-%d.png", size)
    with tempfile.TemporaryDirectory() as scratch:
        frames = []
        for size in ICO_SIZES:
            path = Path(scratch) / f"{size}.png"
            render_png(size, path)
            frames.append(Image.open(path).convert("RGBA"))
        # Each size is drawn on its own: Inkscape's small renders stay sharper than downscaling.
        frames[-1].save(
            ICON_DIR / "claudemeter.ico",
            sizes=[(s, s) for s in ICO_SIZES],
            append_images=frames[:-1],
        )
        for frame in frames:
            frame.close()
    LOG.info("wrote claudemeter.ico with sizes %s", ICO_SIZES)
    return 0


if __name__ == "__main__":
    sys.exit(main())
