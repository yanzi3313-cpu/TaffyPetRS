//! 素材加载与校验。

use crate::constants::{CELL_H, SHEET_H, SHEET_W};

pub struct Sheet {
    pub rgba: Vec<u8>,
}

impl Sheet {
    pub fn load(path: &std::path::Path) -> Result<Sheet, String> {
        let rgba = std::fs::read(path).map_err(|e| format!("读不到素材：{e}"))?;
        let need = (SHEET_W * SHEET_H * 4) as usize;
        if rgba.len() < need {
            return Err(format!(
                "素材大小不对：需要 {need} 字节，实际 {} 字节",
                rgba.len()
            ));
        }
        Ok(Sheet { rgba })
    }

    /// 取某行某列的像素起始下标
    #[inline]
    pub fn pixel_index(&self, row: usize, col: usize) -> usize {
        (row * CELL_H as usize * SHEET_W as usize + col * 192) * 4
    }
}
