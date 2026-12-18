"""Writes the JoF Launcher's own repository (github.com/JediofFreedom/JoF_Launcher)
from this one: the shared code, with the JoF Launcher's half of every choice and
nothing of the SJK Launcher's.

    python scripts/export_jof.py <checkout of JoF_Launcher>

What it does, in the checkout given:
  - removes every tracked file but `.git` (so a file dropped here is dropped there),
  - copies this repository's tracked files, leaving out the SJK Launcher's own (its
    logo and icon, its look, the Sith cloud server, the scripts that make them),
  - puts the JoF look at `src/look.rs` (here it is `src/look/jof.rs`),
  - lays `jof-repo/` over it (brand, build scripts, workflow, README, licence),
  - writes `Cargo.toml` as a single `jof-launcher` package without the `jof` feature,
    and lets cargo drop from `Cargo.lock` what only the left-out parts needed.

Safety: it writes only inside the checkout given, refuses a folder that is not a git
checkout or that is this repository, and never commits or pushes. Read `git status`
there, build, then commit by hand. The JoF repository is never edited by hand: change
things here (or in `jof-repo/`) and export again.
"""

import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OVERLAY = ROOT / "jof-repo"

# Tracked here, not part of the JoF Launcher.
LEFT_OUT = (
    "sith-cloud/",
    "jof-repo/",
    "src/look/",
    "src/look.rs",
    "assets/sjk-logo-512.png",
    "assets/launcher-icon.ico",
    "assets/launcher-icon.png",
    "scripts/build_extras.py",
    "scripts/launcher_icon.py",
    "scripts/launcher_ico.py",
    "scripts/export_jof.py",
    "Cargo.toml",
)


def git(*arguments, cwd):
    return subprocess.run(["git", *arguments], cwd=cwd, check=True, capture_output=True, text=True).stdout


def swap(text, old, new):
    """Replaces the one place `old` stands in; a second place or none is a change here
    this script does not know about yet."""
    if text.count(old) != 1:
        sys.exit(f"export_jof: expected exactly one {old!r} in Cargo.toml, found {text.count(old)}")
    return text.replace(old, new)


def manifest():
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8").replace("\r\n", "\n")
    text = swap(text, '[workspace]\nmembers = [".", "sith-cloud"]\n\n', "")
    text = swap(text, 'name = "sjk-launcher"\nversion', 'name = "jof-launcher"\nversion')
    text = swap(
        text,
        'description = "Installs, updates and starts SJK and JoF EternalJK, and fetches JoF content"',
        'description = "The Jedi of Freedom clan\'s launcher: installs, updates and starts JoF EternalJK and Sun JK, and fetches JoF content"',
    )
    text, found = re.subn(r"\[features\]\n(?:[^\[\n].*\n)*\n", "", text)
    if found != 1:
        sys.exit("export_jof: the [features] section of Cargo.toml is not where it was")
    text = swap(text, '[[bin]]\nname = "sjk-launcher"', '[[bin]]\nname = "jof-launcher"')
    text = swap(text, "# Puts the brand's icon into the Windows exe (build.rs).", "# Puts the icon into the Windows exe (build.rs).")
    return text


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = Path(sys.argv[1]).resolve()
    if not (out / ".git").exists():
        sys.exit(f"export_jof: {out} is not a git checkout")
    if out == ROOT or ROOT in out.parents:
        sys.exit("export_jof: that is this repository")

    for name in git("ls-files", "-z", cwd=out).split("\0"):
        if name:
            (out / name).unlink(missing_ok=True)

    # Tracked files as git holds them (LF), whatever this checkout's line endings are.
    for name in git("ls-files", "-z", cwd=ROOT).split("\0"):
        if not name or name.startswith(LEFT_OUT):
            continue
        data = (ROOT / name).read_bytes()
        if b"\0" not in data[:8000]:
            data = data.replace(b"\r\n", b"\n")
        write(out / name, data)

    write(out / "src" / "look.rs", (ROOT / "src" / "look" / "jof.rs").read_bytes().replace(b"\r\n", b"\n"))
    for path in OVERLAY.rglob("*"):
        if path.is_file():
            write(out / path.relative_to(OVERLAY), path.read_bytes().replace(b"\r\n", b"\n"))
    write(out / "Cargo.toml", manifest().encode("utf-8"))

    # The lock keeps every version it has; cargo only renames the package in it and
    # drops what the left-out parts alone needed.
    lock = (out / "Cargo.lock").read_text(encoding="utf-8")
    (out / "Cargo.lock").write_text(lock.replace('name = "sjk-launcher"', 'name = "jof-launcher"'), encoding="utf-8", newline="\n")
    subprocess.run(["cargo", "metadata", "--format-version", "1"], cwd=out, check=True, capture_output=True)

    for folder in sorted((path for path in out.rglob("*") if path.is_dir() and ".git" not in path.parts and "target" not in path.parts), reverse=True):
        if not any(folder.iterdir()):
            folder.rmdir()
    print(f"Wrote the JoF Launcher into {out}")
    print(git("status", "--short", cwd=out) or "Nothing changed.")


if __name__ == "__main__":
    main()
