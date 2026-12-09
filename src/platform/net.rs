//! WinHTTP GET，只负责把响应体读成字符串。

use super::ffi::*;
use std::ffi::c_void;

pub fn get(host: &str, path: &str) -> Option<String> {
    unsafe {
        let agent = wide("TaffyPetRS/2.0");
        let session = WinHttpOpen(agent.as_ptr(), 0, std::ptr::null(), std::ptr::null(), 0);
        if session.is_null() {
            return None;
        }
        WinHttpSetTimeouts(session, 5000, 5000, 8000, 8000);
        let host_w = wide(host);
        let conn = WinHttpConnect(session, host_w.as_ptr(), 443, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return None;
        }
        let verb = wide("GET");
        let path_w = wide(path);
        let req = WinHttpOpenRequest(
            conn,
            verb.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            0x0080_0000,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return None;
        }

        let mut body: Vec<u8> = Vec::new();
        if WinHttpSendRequest(req, std::ptr::null(), 0, std::ptr::null_mut(), 0, 0, 0) != 0
            && WinHttpReceiveResponse(req, std::ptr::null_mut()) != 0
        {
            loop {
                let mut buf = [0u8; 4096];
                let mut read: u32 = 0;
                if WinHttpReadData(req, buf.as_mut_ptr() as *mut c_void, 4096, &mut read) == 0
                    || read == 0
                {
                    break;
                }
                body.extend_from_slice(&buf[..read as usize]);
                if body.len() > 65536 {
                    break;
                }
            }
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);

        if body.is_empty() {
            None
        } else {
            Some(String::from_utf8_lossy(&body).to_string())
        }
    }
}
