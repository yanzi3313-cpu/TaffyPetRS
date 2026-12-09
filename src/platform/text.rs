//! GDI+ 文字：全工程唯一碰 GDI+ 的地方。

use super::ffi::*;

pub struct TextPainter {
    image: *mut c_void,
    g: *mut c_void,
    font: *mut c_void,
    fmt: *mut c_void,
    family: *mut c_void,
    brush: *mut c_void,
}

// GDI+ 对象只在 UI 线程使用，手动放行。
unsafe impl Send for TextPainter {}

impl TextPainter {
    pub fn new(bits: *mut u8, w: i32, h: i32) -> Option<TextPainter> {
        unsafe {
            let mut image: *mut c_void = std::ptr::null_mut();
            if GdipCreateBitmapFromScan0(w, h, w * 4, 0x000E_200B, bits, &mut image) != 0 {
                return None;
            }
            let mut g: *mut c_void = std::ptr::null_mut();
            GdipGetImageGraphicsContext(image, &mut g);
            GdipSetTextRenderingHint(g, 3);
            GdipSetSmoothingMode(g, 4);

            let mut family: *mut c_void = std::ptr::null_mut();
            let name = wide("Microsoft YaHei UI");
            GdipCreateFontFamilyFromName(name.as_ptr(), std::ptr::null_mut(), &mut family);

            let mut font: *mut c_void = std::ptr::null_mut();
            GdipCreateFont(family, 13.0, 0, 2, &mut font); // UnitPixel = 2

            let mut fmt: *mut c_void = std::ptr::null_mut();
            GdipCreateStringFormat(0x1000, 0, &mut fmt); // StringFormatFlagsNoWrap

            let mut brush: *mut c_void = std::ptr::null_mut();
            GdipCreateSolidFill(crate::constants::TEXT_COLOR, &mut brush);

            Some(TextPainter {
                image,
                g,
                font,
                fmt,
                family,
                brush,
            })
        }
    }

    pub fn draw_lines(&self, lines: &[String], x: f32, y: f32, w: f32, line_h: f32) {
        if self.g.is_null() {
            return;
        }
        unsafe {
            let mut cy = y;
            for line in lines {
                let txt: Vec<u16> = line.encode_utf16().collect();
                let rect = RectF { x, y: cy, w, h: line_h };
                GdipDrawString(
                    self.g,
                    txt.as_ptr(),
                    txt.len() as i32,
                    self.font,
                    &rect,
                    self.fmt,
                    self.brush,
                );
                cy += line_h;
            }
        }
    }
}

impl Drop for TextPainter {
    fn drop(&mut self) {
        unsafe {
            if !self.brush.is_null() {
                GdipDeleteBrush(self.brush);
            }
            if !self.fmt.is_null() {
                GdipDeleteStringFormat(self.fmt);
            }
            if !self.font.is_null() {
                GdipDeleteFont(self.font);
            }
            if !self.family.is_null() {
                GdipDeleteFontFamily(self.family);
            }
            if !self.g.is_null() {
                GdipDeleteGraphics(self.g);
            }
            if !self.image.is_null() {
                GdipDisposeImage(self.image);
            }
        }
    }
}
