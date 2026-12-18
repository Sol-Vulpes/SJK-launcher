"""The launcher's Windows icon file, made from its PNG icon so Explorer, the taskbar's
pinned entry and shortcuts show the same badge as the window and tray.

    python scripts/launcher_ico.py

Needs Pillow. Writes assets/jof/launcher-icon.ico, which build.rs embeds into the exe.
Run again after changing launcher-icon.png (scripts/jof_art.py draws that one).
"""

from pathlib import Path

from PIL import Image

SIZES = [(16, 16), (20, 20), (24, 24), (32, 32), (40, 40), (48, 48), (64, 64), (128, 128), (256, 256)]
FOLDER = Path(__file__).resolve().parent.parent / "assets" / "jof"

icon = Image.open(FOLDER / "launcher-icon.png").convert("RGBA")
icon.save(FOLDER / "launcher-icon.ico", sizes=SIZES)
print(FOLDER / "launcher-icon.ico")
