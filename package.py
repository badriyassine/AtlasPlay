"""Bundle only the release binaries, dashboard, notices and matching source."""
from pathlib import Path
import shutil
import zipfile
import sys
import re

root = Path(__file__).resolve().parent
src = root / "source/AtlasPlay"
version = (src/"atlas-version.txt").read_text().strip()
if not re.fullmatch(r"(?:0|[1-9][0-9]{0,4})(?:[.](?:0|[1-9][0-9]{0,4})){3}", version) or any(int(n)>65535 for n in version.split(".")):
    raise ValueError("Use four Windows version numbers in atlas-version.txt")
(root/"release-version.nsh").write_text(f'!define ATLAS_VERSION "{version}"\n')
release = root / ("target/release" if "--msvc" in sys.argv else "target/x86_64-pc-windows-gnu/release")
stage = root / "stage"
binaries = {
    "westplay.exe": "AtlasPlay.exe",
    "westplay-probe.exe": "westplay-probe.exe",
    "westplay-maps.exe": "AtlasPlay-Maps.exe",
    "westplay.dll": "westplay.dll",
    "WebView2Loader.dll": "WebView2Loader.dll",
}
if "--msvc" in sys.argv and not (release/"WebView2Loader.dll").exists():
    # MSVC links the loader statically. Include the matching redistributable if present.
    loader = next((release/"build").glob("webview2-com-sys-*/out/x64/WebView2Loader.dll"),None)
    if loader is not None:
        shutil.copy2(loader,release/"WebView2Loader.dll")
    else:
        binaries.pop("WebView2Loader.dll")
for f in binaries:
    assert (release / f).is_file(), f
assert (src / "ui/dist/cabin.html").exists()
# Remove only the superseded Vite assets from earlier builds of this installer.
with (root / "cleanup-old-ui.nsh").open("w",encoding="utf-8") as old:
    for name in (root/"old-ui.txt").read_text().splitlines():
        if name and Path(name).name==name and name not in (".","..") and not (src/"ui/dist/assets"/name).exists():
            assert all(c.isalnum() or c in "-_." for c in name)
            old.write(f'Delete "$INSTDIR\\ui\\assets\\{name}"\n')
if stage.exists():
    shutil.rmtree(stage)
stage.mkdir()
for name, dest in binaries.items():
    shutil.copy2(release / name, stage / dest)
shutil.copytree(src / "ui/dist", stage / "ui")
shutil.copy2(src / "LICENSE", stage / "LICENSE.txt")
for f in ("THIRD_PARTY_NOTICES.md","THIRD_PARTY_LICENSES.md","CHANGES-AtlasPlay.md"):
    shutil.copy2(src / f, stage / f)
(stage / "START-HERE.txt").write_bytes((root / "START-HERE.txt").read_text().replace("\n","\r\n").encode())
(stage / "Source").mkdir()
with zipfile.ZipFile(stage / "Source/AtlasPlay-Source.zip","w",zipfile.ZIP_DEFLATED,compresslevel=6) as z:
    def add_tree(d):
        for p in sorted(d.iterdir()):
            if p.name in (".git", "node_modules", "target", "__pycache__") or p in (src/"ui/dist",src/"app/gen"):
                continue
            if p.is_dir():
                add_tree(p)
            elif p.is_file() and p.suffix not in (".log",".tsbuildinfo",".pyc"):
                z.write(p,p.relative_to(root))
    add_tree(src)
    for f in ("README.md","BUILD-WINDOWS.md","Build-Release.cmd","installer.nsi","package.py","START-HERE.txt","old-ui.txt"):
        z.write(root / f,f)

paths = list(stage.rglob("*"))
with (root / "uninstall-files.nsh").open("w",encoding="utf-8") as out:
    for f in sorted(paths,key=lambda p:(p.is_dir(),-len(p.parts),str(p))):
        rel = str(f.relative_to(stage)).replace("/", "\\").replace("$", "$$")
        op = "RMDir" if f.is_dir() else "Delete"
        out.write(f'{op} "$INSTDIR\\{rel}"\n')
print("Installer payload",sum(p.is_file() for p in paths),"files")
