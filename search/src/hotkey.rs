use eframe::egui;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

const HOTKEY_ALT_SPACE: i32 = 0xFA57;
const HOTKEY_CTRL_ALT_SPACE: i32 = 0xFA58;
const VK_SPACE: u32 = 0x20;

pub fn start_hotkey_listener(ctx: egui::Context, toggle_flag: Arc<AtomicBool>) {
    thread::spawn(move || unsafe {
        let alt_mods = HOT_KEY_MODIFIERS(MOD_ALT.0 | MOD_NOREPEAT.0);
        let ctrl_alt_mods = HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0 | MOD_NOREPEAT.0);
        let ok1 = RegisterHotKey(HWND::default(), HOTKEY_ALT_SPACE, alt_mods, VK_SPACE).is_ok();
        let ok2 =
            RegisterHotKey(HWND::default(), HOTKEY_CTRL_ALT_SPACE, ctrl_alt_mods, VK_SPACE)
                .is_ok();
        if !ok1 && !ok2 {
            return;
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            if msg.message == WM_HOTKEY
                && (msg.wParam.0 as i32 == HOTKEY_ALT_SPACE
                    || msg.wParam.0 as i32 == HOTKEY_CTRL_ALT_SPACE)
            {
                toggle_flag.store(true, Ordering::SeqCst);
                ctx.request_repaint();
            }
        }
    });
}
