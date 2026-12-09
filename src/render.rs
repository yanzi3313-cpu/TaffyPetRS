//! 帧合成：精灵 + 气泡底 + 文字，写进 Canvas 的 RGBA buffer。

use crate::assets::Sheet;
use crate::constants::*;
use crate::platform::gdi::Canvas;
use crate::platform::text::TextPainter;
use crate::sprite::Anim;

pub fn compose(
    canvas: &mut Canvas,
    sheet: &Sheet,
    anim: &Anim,
    cw: i32,
    ch: i32,
    bubble: Option<&[String]>,
    painter: &TextPainter,
) {
    let w = canvas.w;
    let h = canvas.h;
    let buf = canvas.buffer();
    buf.fill(0);

    let row = anim.row;
    let max_col = FRAME_COUNTS[row].saturating_sub(1);
    let col = anim.col.min(max_col);

    let ox = (w - cw) / 2;
    let oy = h - ch;

    for dy in 0..ch {
        let sy = (dy as i64 * CELL_H as i64 / ch as i64) as i32;
        for dx in 0..cw {
            let sx = (dx as i64 * CELL_W as i64 / cw as i64) as i32;
            let si = (((row as i32 * CELL_H + sy) * SHEET_W + (col as i32 * CELL_W + sx)) * 4) as usize;
            if si + 3 >= sheet.rgba.len() {
                continue;
            }
            let a = sheet.rgba[si + 3] as u32;
            if a == 0 {
                continue;
            }
            let di = (((oy + dy) * w + (ox + dx)) * 4) as usize;
            if di + 3 >= buf.len() {
                continue;
            }
            buf[di] = ((sheet.rgba[si + 2] as u32 * a) / 255) as u8;
            buf[di + 1] = ((sheet.rgba[si + 1] as u32 * a) / 255) as u8;
            buf[di + 2] = ((sheet.rgba[si] as u32 * a) / 255) as u8;
            buf[di + 3] = a as u8;
        }
    }

    if let Some(lines) = bubble {
        if lines.is_empty() {
            return;
        }
        let lh = BUBBLE_LINE_H;
        let bh = BUBBLE_TOP * 2 + lh * lines.len() as i32;
        let bx = 6;
        let by = BUBBLE_TOP;
        let bw = w - 12;
        fill_round_rect(buf, w, h, bx, by, bw, bh, BUBBLE_RADIUS, BUBBLE_FILL, BUBBLE_BORDER);

        let tx = (bx + BUBBLE_PAD_X) as f32;
        let ty = (by + BUBBLE_TOP) as f32;
        let tw = (bw - BUBBLE_PAD_X * 2) as f32;
        painter.draw_lines(lines, tx, ty, tw, lh as f32);
    }
}

fn fill_round_rect(
    buf: &mut [u8],
    w: i32,
    h: i32,
    x0: i32,
    y0: i32,
    cw: i32,
    chh: i32,
    r: i32,
    fill: [u8; 4],
    border: [u8; 4],
) {
    let x1 = (x0 + cw).min(w) - 1;
    let y1 = (y0 + chh).min(h) - 1;

    let inside = |x: i32, y: i32| -> bool {
        if x < x0 || x > x1 || y < y0 || y > y1 {
            return false;
        }
        let cx = if x < x0 + r {
            x0 + r
        } else if x > x1 - r {
            x1 - r
        } else {
            x
        };
        let cy = if y < y0 + r {
            y0 + r
        } else if y > y1 - r {
            y1 - r
        } else {
            y
        };
        let dx = x - cx;
        let dy = y - cy;
        dx * dx + dy * dy <= r * r
    };

    for y in y0.max(0)..=y1 {
        for x in x0.max(0)..=x1 {
            if !inside(x, y) {
                continue;
            }
            let edge = !inside(x - 1, y) || !inside(x + 1, y) || !inside(x, y - 1) || !inside(x, y + 1);
            let c = if edge { border } else { fill };
            let idx = ((y * w + x) * 4) as usize;
            if idx + 3 >= buf.len() {
                continue;
            }
            let a = c[3] as u32;
            buf[idx] = ((c[2] as u32 * a) / 255) as u8;
            buf[idx + 1] = ((c[1] as u32 * a) / 255) as u8;
            buf[idx + 2] = ((c[0] as u32 * a) / 255) as u8;
            buf[idx + 3] = a as u8;
        }
    }
}
