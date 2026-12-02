use eframe::egui;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, FindWindowW, GetMessageW, IsWindowVisible, SetForegroundWindow, ShowWindow,
    MSG, SW_HIDE, SW_SHOW, WM_HOTKEY,
};

const HOTKEY_CTRL_SPACE: i32 = 0xFA57;
const HOTKEY_ALT_GRAVE: i32 = 0xFA58;
const HOTKEY_CTRL_ALT_SPACE: i32 = 0xFA59;
const HOTKEY_CTRL_SHIFT_SPACE: i32 = 0xFA5A;
const VK_SPACE: u32 = 0x20;
const VK_OEM_3: u32 = 0xC0;

pub fn start_hotkey_listener(ctx: egui::Context, focus_flag: Arc<AtomicBool>) {
    thread::spawn(move || unsafe {
        let ctrl_space = HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_NOREPEAT.0);
        let alt_grave = HOT_KEY_MODIFIERS(MOD_ALT.0 | MOD_NOREPEAT.0);
        let ctrl_alt_space = HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0 | MOD_NOREPEAT.0);
        let ctrl_shift_space = HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_SHIFT.0 | MOD_NOREPEAT.0);

        let ok1 = RegisterHotKey(HWND::default(), HOTKEY_CTRL_SPACE, ctrl_space, VK_SPACE).is_ok();
        let ok2 = RegisterHotKey(HWND::default(), HOTKEY_ALT_GRAVE, alt_grave, VK_OEM_3).is_ok();
        let ok3 =
            RegisterHotKey(HWND::default(), HOTKEY_CTRL_ALT_SPACE, ctrl_alt_space, VK_SPACE)
                .is_ok();
        let ok4 = RegisterHotKey(
            HWND::default(),
            HOTKEY_CTRL_SHIFT_SPACE,
            ctrl_shift_space,
            VK_SPACE,
        )
        .is_ok();

        if !ok1 && !ok2 && !ok3 && !ok4 {
            return;
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            if msg.message == WM_HOTKEY
                && matches!(
                    msg.wParam.0 as i32,
                    HOTKEY_CTRL_SPACE
                        | HOTKEY_ALT_GRAVE
                        | HOTKEY_CTRL_ALT_SPACE
                        | HOTKEY_CTRL_SHIFT_SPACE
                )
            {
                if let Ok(hwnd) = FindWindowW(PCWSTR::null(), w!("fastSearch")) {
                    if !hwnd.0.is_null() {
                        if IsWindowVisible(hwnd).as_bool() {
                            let _ = ShowWindow(hwnd, SW_HIDE);
                        } else {
                            let _ = ShowWindow(hwnd, SW_SHOW);
                            let _ = BringWindowToTop(hwnd);
                            let _ = SetForegroundWindow(hwnd);
                            focus_flag.store(true, Ordering::SeqCst);
                            ctx.request_repaint();
                        }
                    }
                }
            }
        }
    });
}
