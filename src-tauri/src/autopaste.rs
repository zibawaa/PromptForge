#[cfg(target_os = "windows")]
mod imp {
    use std::mem::{size_of, zeroed};

    const INPUT_KEYBOARD: u32 = 1;
    const KEYEVENTF_KEYUP: u32 = 0x0002;
    const VK_CONTROL: u16 = 0x11;
    const VK_V: u16 = 0x56;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MouseInput {
        dx: i32,
        dy: i32,
        mouse_data: u32,
        dw_flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct KeybdInput {
        w_vk: u16,
        w_scan: u16,
        dw_flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    union InputUnion {
        mi: MouseInput,
        ki: KeybdInput,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub(crate) struct WinInput {
        r#type: u32,
        u: InputUnion,
    }

    #[link(name = "user32")]
    extern "system" {
        fn SendInput(c_inputs: u32, p_inputs: *const WinInput, cb_size: i32) -> u32;
    }

    fn key_input(vk: u16, flags: u32) -> WinInput {
        let mut inp: WinInput = unsafe { zeroed() };
        inp.r#type = INPUT_KEYBOARD;
        inp.u.ki = KeybdInput {
            w_vk: vk,
            w_scan: 0,
            dw_flags: flags,
            time: 0,
            dw_extra_info: 0,
        };
        inp
    }

    pub fn paste_via_ctrl_v() -> Result<(), String> {
        let inputs = [
            key_input(VK_CONTROL, 0),
            key_input(VK_V, 0),
            key_input(VK_V, KEYEVENTF_KEYUP),
            key_input(VK_CONTROL, KEYEVENTF_KEYUP),
        ];
        let sent = unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                size_of::<WinInput>() as i32,
            )
        };
        if sent == inputs.len() as u32 {
            Ok(())
        } else {
            Err(format!(
                "Win32 SendInput injected {sent}/{} keystroke events (clipboard is still ready).",
                inputs.len()
            ))
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use std::process::Command;

    pub fn paste_via_ctrl_v() -> Result<(), String> {
        let status = Command::new("osascript")
            .args([
                "-e",
                "tell application \"System Events\" to keystroke \"v\" using command down",
            ])
            .status();
        let _ = status;
        Ok(())
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use std::env;
    use std::process::Command;

    pub fn paste_via_ctrl_v() -> Result<(), String> {
        if env::var_os("WAYLAND_DISPLAY").is_some() {
            if let Ok(status) = Command::new("wtype")
                .args(["-M", "ctrl", "-k", "v", "-m", "ctrl"])
                .status()
            {
                if status.success() {
                    return Ok(());
                }
            }
        }
        let _ = Command::new("xdotool")
            .args(["key", "--clearmodifiers", "ctrl+v"])
            .status();
        Ok(())
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
mod imp {
    pub fn paste_via_ctrl_v() -> Result<(), String> {
        Ok(())
    }
}

/// Simulates Ctrl+V into the currently focused editor window after HUD dismissal.
pub fn paste_via_ctrl_v() -> Result<(), String> {
    imp::paste_via_ctrl_v()
}

#[cfg(all(test, target_os = "windows", target_pointer_width = "64"))]
mod tests {
    use super::imp::WinInput;

    #[test]
    fn win32_input_struct_matches_x64_abi_size() {
        assert_eq!(std::mem::size_of::<WinInput>(), 40);
    }
}
