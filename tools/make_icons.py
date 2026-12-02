import os
import shutil
import subprocess
import tempfile
from PIL import Image

ASSETS = os.path.join(os.path.dirname(__file__), "..", "assets", "icons")
APPS = ["fastNotepad", "fastSearch", "fastImage", "fastBrowse"]
SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]


def find_browser():
    for p in (
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    ):
        if os.path.exists(p):
            return p
    raise SystemExit("Edge or Chrome is required to render SVG icons")


def render_svg(svg_path, size, work, exe):
    page = os.path.join(work, f"icon-{size}.html")
    with open(svg_path, encoding="utf-8") as f:
        svg = f.read()
    svg = svg.replace("<svg ", f'<svg width="{size}" height="{size}" ', 1)
    with open(page, "w", encoding="utf-8") as f:
        f.write(
            f"<!doctype html><html><body style='margin:0;background:transparent'>{svg}</body></html>"
        )
    out = os.path.join(work, f"icon-{size}.png")
    subprocess.run(
        [
            exe,
            "--headless=new",
            "--disable-gpu",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            f"--user-data-dir={os.path.join(work, 'profile')}",
            "--default-background-color=00000000",
            f"--window-size={size},{size}",
            f"--screenshot={out}",
            "file:///" + page.replace("\\", "/"),
        ],
        check=True,
        capture_output=True,
    )
    return Image.open(out).convert("RGBA").crop((0, 0, size, size))


def main():
    exe = find_browser()
    for name in APPS:
        svg_path = os.path.join(ASSETS, f"{name}.svg")
        work = tempfile.mkdtemp(prefix=f"{name}-icon-")
        try:
            images = [render_svg(svg_path, s, work, exe) for s in SIZES]
            biggest = images[-1]
            ico_out = os.path.join(ASSETS, f"{name}.ico")
            png_out = os.path.join(ASSETS, f"{name}.png")
            biggest.save(
                ico_out,
                sizes=[(s, s) for s in SIZES],
                append_images=images[:-1],
                bitmap_format="bmp",
            )
            biggest.save(png_out)
            print("wrote", ico_out)
        finally:
            shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
