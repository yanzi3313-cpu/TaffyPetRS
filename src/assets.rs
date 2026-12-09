//! 素材加载与校验。
//!
//! 优先读 exe 旁边的 `assets\skin.rgba`，方便换皮肤；
//! 找不到时用编进 exe 的内嵌图集（`--features embed-skin`），
//! 这样发布包只需要一个 exe，双击就能跑。

use crate::constants::{CELL_H, SHEET_H, SHEET_W};

pub struct Sheet {
    pub rgba: Vec<u8>,
    pub embedded: bool,
}

impl Sheet {
    pub fn load(path: &std::path::Path) -> Result<Sheet, String> {
        let need = (SHEET_W * SHEET_H * 4) as usize;

        if let Ok(rgba) = std::fs::read(path) {
            if rgba.len() >= need {
                return Ok(Sheet { rgba, embedded: false });
            }
            #[cfg(not(feature = "embed-skin"))]
            return Err(format!(
                "素材大小不对：需要 {need} 字节，实际 {} 字节",
                rgba.len()
            ));
        }

        #[cfg(feature = "embed-skin")]
        {
            let rgba = include_bytes!("../assets/skin.rgba").to_vec();
            if rgba.len() < need {
                return Err("内置素材大小不对".to_string());
            }
            return Ok(Sheet { rgba, embedded: true });
        }

        #[cfg(not(feature = "embed-skin"))]
        Err(format!("读不到素材：{}", path.display()))
    }

    /// 取某行某列的像素起始下标
    #[inline]
    pub fn pixel_index(&self, row: usize, col: usize) -> usize {
        (row * CELL_H as usize * SHEET_W as usize + col * 192) * 4
    }
}
