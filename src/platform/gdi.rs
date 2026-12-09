//! 32bpp DIB 画布：给渲染层一块 RGBA buffer，再整块提交给分层窗口。

use super::ffi::*;

pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub memdc: HDC,
    pub hbmp: HBITMAP,
    pub bits: *mut u8,
}

// GDI 句柄与 DIB 指针只在本进程 UI 线程使用，手动放行。
unsafe impl Send for Canvas {}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Option<Canvas> {
        unsafe {
            let screen = GetDC(0);
            let memdc = CreateCompatibleDC(screen);
            ReleaseDC(0, screen);
            if memdc == 0 {
                return None;
            }
            let bi = BitmapInfo {
                header: BitmapInfoHeader {
                    size: 40,
                    width: w,
                    height: -h,
                    planes: 1,
                    bit_count: 32,
                    compression: 0,
                    size_image: (w * h * 4) as u32,
                    x_pels: 0,
                    y_pels: 0,
                    clr_used: 0,
                    clr_important: 0,
                },
                colors: [RgbQuad::default()],
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let hbmp = CreateDIBSection(memdc, &bi, 0, &mut bits, 0, 0);
            if hbmp == 0 || bits.is_null() {
                DeleteDC(memdc);
                return None;
            }
            SelectObject(memdc, hbmp);
            Some(Canvas {
                w,
                h,
                memdc,
                hbmp,
                bits: bits as *mut u8,
            })
        }
    }

    pub fn buffer(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h * 4) as usize) }
    }

    pub fn commit(&self, hwnd: HWND, x: i32, y: i32) {
        unsafe {
            let screen = GetDC(0);
            let pos = Point { x, y };
            let size = Size { cx: self.w, cy: self.h };
            let src = Point { x: 0, y: 0 };
            let blend = BlendFunction {
                blend_op: AC_SRC_OVER,
                blend_flags: 0,
                source_constant_alpha: 255,
                alpha_format: AC_SRC_ALPHA,
            };
            UpdateLayeredWindow(
                hwnd,
                screen,
                &pos,
                &size,
                self.memdc,
                &src,
                0,
                &blend as *const _,
                ULW_ALPHA,
            );
            ReleaseDC(0, screen);
        }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            if self.hbmp != 0 {
                DeleteObject(self.hbmp);
            }
            if self.memdc != 0 {
                DeleteDC(self.memdc);
            }
        }
    }
}
