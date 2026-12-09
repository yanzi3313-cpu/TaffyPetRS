"""从 skin.rgba 首帧裁一张头像，生成 Windows 图标。

用法：
    python make_ico.py [skin.rgba] [输出.ico]
默认：assets/skin.rgba -> assets/taffy.ico

规格：8 列 × 11 行、单元格 192×208；取首帧头部正方形并留一点边距，多尺寸打包。
"""
import sys
from pathlib import Path

from PIL import Image

src = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("assets/skin.rgba")
out = Path(sys.argv[2]) if len(sys.argv) > 2 else Path("assets/taffy.ico")
W, H = 1536, 2288

im = Image.frombytes("RGBA", (W, H), src.read_bytes())
cell = im.crop((0, 0, 192, 208))
x0, y0, x1, y1 = cell.getbbox()
side = x1 - x0
head = cell.crop((x0, y0, x1, y0 + side))

pad = int(side * 0.06)
canvas = Image.new("RGBA", (side + pad * 2, side + pad * 2), (0, 0, 0, 0))
canvas.paste(head, (pad, pad), head)

out.parent.mkdir(parents=True, exist_ok=True)
canvas.save(out, sizes=[(256, 256), (128, 128), (64, 64), (48, 48), (32, 32), (16, 16)])
print("icon:", out, canvas.size)
