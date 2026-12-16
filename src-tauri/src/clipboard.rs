//! Writes text to the system clipboard for the menus' copy buttons. The webview's own clipboard call needs a focused
//! page and a fresh click, so on some machines it was refused and the button did nothing.

#[tauri::command]
pub fn copy_text(window: tauri::WebviewWindow, text: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let _ = window;
        mac_write(&objc2_app_kit::NSPasteboard::generalPasteboard(), &text)
    }
    #[cfg(windows)]
    {
        win_write(window.hwnd().map_err(|e| e.to_string())?.0 as _, &text)
    }
}

#[cfg(target_os = "macos")]
fn mac_write(board: &objc2_app_kit::NSPasteboard, text: &str) -> Result<(), String> {
    board.clearContents();
    let string_type = unsafe { objc2_app_kit::NSPasteboardTypeString };
    board
        .setString_forType(&objc2_foundation::NSString::from_str(text), string_type)
        .then_some(())
        .ok_or_else(|| "the pasteboard refused the text".to_string())
}

#[cfg(windows)]
const CF_UNICODETEXT: u32 = 13;

/// `owner`: a window of this process; without one, SetClipboardData may fail.
#[cfg(windows)]
fn win_write(owner: windows_sys::Win32::Foundation::HWND, text: &str) -> Result<(), String> {
    use windows_sys::Win32::Foundation::GlobalFree;
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

    let fail = |what: &str| Err(format!("{what}: {}", std::io::Error::last_os_error()));
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        // Another app (a clipboard manager) may hold it for a moment.
        let mut tries = 0;
        while OpenClipboard(owner) == 0 {
            tries += 1;
            if tries == 10 {
                return fail("OpenClipboard");
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let result = (|| {
            let mem = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
            if mem.is_null() {
                return fail("GlobalAlloc");
            }
            let to = GlobalLock(mem) as *mut u16;
            if to.is_null() {
                let failed = fail("GlobalLock");
                GlobalFree(mem);
                return failed;
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), to, wide.len());
            GlobalUnlock(mem);
            // On success the clipboard owns the memory.
            if EmptyClipboard() == 0 || SetClipboardData(CF_UNICODETEXT, mem as _).is_null() {
                let failed = fail("SetClipboardData");
                GlobalFree(mem);
                return failed;
            }
            Ok(())
        })();
        CloseClipboard();
        result
    }
}

#[cfg(test)]
mod tests {
    const TEXT: &str = "{\n  \"mèo\": \"猫 🐈\"\n}";

    /// On a pasteboard of its own, so the user's clipboard stays.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_text_lands_on_the_pasteboard() {
        use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
        let board = NSPasteboard::pasteboardWithUniqueName();
        super::mac_write(&board, "old").unwrap();
        super::mac_write(&board, TEXT).unwrap();
        assert_eq!(board.stringForType(unsafe { NSPasteboardTypeString }).unwrap().to_string(), TEXT);
        let _: () = unsafe { objc2::msg_send![&*board, releaseGlobally] };
    }

    /// Writes the real clipboard: Windows has only one.
    #[cfg(windows)]
    #[test]
    fn the_text_lands_on_the_clipboard() {
        use windows_sys::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
        use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
        use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_POPUP};
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        unsafe {
            let null = std::ptr::null_mut();
            let hwnd = CreateWindowExW(0, class.as_ptr(), std::ptr::null(), WS_POPUP, 0, 0, 1, 1, null, null, null, std::ptr::null());
            assert!(!hwnd.is_null());
            super::win_write(hwnd, "old").unwrap();
            super::win_write(hwnd, TEXT).unwrap();
            assert_ne!(OpenClipboard(hwnd), 0);
            let mem = GetClipboardData(super::CF_UNICODETEXT);
            let from = GlobalLock(mem as _) as *const u16;
            let len = (0..).take_while(|&i| *from.add(i) != 0).count();
            let got = String::from_utf16(std::slice::from_raw_parts(from, len)).unwrap();
            GlobalUnlock(mem as _);
            CloseClipboard();
            DestroyWindow(hwnd);
            assert_eq!(got, TEXT);
        }
    }
}
