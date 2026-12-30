"""Bundle and verify a portable release. Run on the target OS after cargo build --release."""
import argparse
import hashlib
import platform
import plistlib
import shutil
import subprocess
import struct
import tempfile
import tomllib
from pathlib import Path

root = Path(__file__).resolve().parents[1]
version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--target", help="Rust target triple for a cross build")
args = parser.parse_args()
target = args.target or ""
system = ("windows" if "windows" in target else "macos" if "apple" in target
          else {"Linux": "linux", "Darwin": "macos", "Windows": "windows"}[platform.system()])
cpu = target.split("-")[0] or platform.machine().lower()
arch = {"amd64": "x86_64", "aarch64": "arm64"}.get(cpu, cpu)
name = f"RepoWalk-{system}-{arch}"
ext = ".exe" if system == "windows" else ""
binary = root / "target" / target / "release"
out = root / "dist"
out.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    package = work / name
    package.mkdir()
    shutil.copy2(root / "LICENSE", package)
    assets = root / "crates/gui/assets"
    for notice in ("codicons-LICENSE.txt", "ui-symbols-LICENSE.txt"):
        shutil.copy2(assets / notice, package)
    icon = assets / "repowalk.png"
    if system == "linux":
        shutil.copy2(icon, package)

    shutil.copytree(root / "fixtures/sample", package / "sample", ignore=shutil.ignore_patterns(".repowalk*", ".git"))
    cli = "repowalk" + ext
    gui = "RepoWalk Desktop" + ext
    if system == "macos":
        gui = "RepoWalk.app/Contents/MacOS/repowalk-gui"
        (package / gui).parent.mkdir(parents=True)
        # ic09 stores a 512px PNG. Create it before signing the entire bundle.
        resource = package / "RepoWalk.app/Contents/Resources/RepoWalk.icns"
        resource.parent.mkdir()
        png = icon.read_bytes()
        assert struct.unpack_from(">II", png, 16) == (512, 512)
        resource.write_bytes(struct.pack(">4sI4sI", b"icns", len(png)+16, b"ic09", len(png)+8) + png)
        (package / "RepoWalk.app/Contents/Info.plist").write_bytes(plistlib.dumps(dict(
            CFBundleName="RepoWalk", CFBundleExecutable="repowalk-gui",
            CFBundleIconFile="RepoWalk.icns",
            CFBundleIdentifier="dev.repowalk.desktop", CFBundlePackageType="APPL",
            CFBundleShortVersionString=version.split("-")[0],
            CFBundleVersion=version.replace("-preview.", "b"),
            NSHighResolutionCapable=True,
        )))
    shutil.copy2(binary / cli, package / cli)
    shutil.copy2(binary / ("repowalk-gui" + ext), package / gui)
    if system == "macos" and platform.system() == "Darwin":
        subprocess.run(["codesign", "--force", "--sign", "-", package / "RepoWalk.app"], check=True)
    launch = "RepoWalk.app" if system == "macos" else gui
    (package / "START HERE.txt").write_text(
        f"RepoWalk {version}  |  {system} {arch}\n\nExtract the whole archive. Open {launch}.\n"
        "Choose a repository folder or try the included sample folder.\n"
        "In Explore, select Graph and click a connection to follow it.\n"
        f"Optional command line from this folder: ./{cli} map sample\n\n"
        "Preview build. No publisher signature or Apple notarization.\n"
        "Verify the archive SHA-256 against the release before running.\n", encoding="utf-8")
    archive = Path(shutil.make_archive(str(out / name), "zip" if ext else "gztar", work, name))
    check = work / "extracted"
    shutil.unpack_archive(archive, check)
    unpacked = check / name
    for path in (gui, cli):
        assert (unpacked / path).read_bytes() == (package / path).read_bytes()
    if not target:
        assert subprocess.check_output([unpacked / cli, "--version"], text=True).strip() == f"repowalk {version}"
        subprocess.run([unpacked / cli, "map", unpacked / "sample"], check=True)
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    (out / (archive.name + ".sha256")).write_text(f"{digest}  {archive.name}\n", encoding="ascii")
    print(archive, digest)
