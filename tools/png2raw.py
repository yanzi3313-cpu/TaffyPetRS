"""把一张 PNG 雪碧图转成运行时可读的裸 RGBA。

用法：
    python png2raw.py [源PNG] [目标.rgba]
默认：assets/skin-a.png -> assets/skin.rgba
"""
import sys
from pathlib import Path

from PIL import Image

src = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("assets/skin-a.png")
dst = Path(sys.argv[2]) if len(sys.argv) > 2 else Path("assets/skin.rgba")

im = Image.open(src).convert("RGBA")
raw = im.tobytes()
dst.parent.mkdir(parents=True, exist_ok=True)
with open(dst, "wb") as f:
    f.write(raw)
print("size", im.size, "bytes", len(raw), "->", dst)
