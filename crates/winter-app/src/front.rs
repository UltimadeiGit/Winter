//! Keeps a window that fills the screen in front of the taskbar of Windows.

use winit::window::Window;

#[cfg(windows)]
mod system {
    // A window is a number here, and nothing else is ever done with it.
    #[link(name = "user32")]
    unsafe extern "system" {
        pub safe fn GetForegroundWindow() -> isize;
        pub safe fn GetTopWindow(within: isize) -> isize;
        pub safe fn GetWindow(window: isize, which: u32) -> isize;
        pub safe fn GetClassNameW(window: isize, name: &mut [u16; 32], most: i32) -> i32;
        pub safe fn GetWindowLongW(window: isize, index: i32) -> i32;
        pub safe fn SetWindowPos(
            window: isize,
            after: isize,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            flags: u32,
        ) -> i32;
    }

    pub const ALWAYS_ON_TOP: isize = -1;
    pub const NO_LONGER: isize = -2;

    pub fn is_always_on_top(window: isize) -> bool {
        GetWindowLongW(window, -20) & 8 != 0
    }

    /// What lies right over the first taskbar, as there is one for each screen.
    pub fn over_the_taskbar() -> Option<isize> {
        let (mut over, mut window) = (None, GetTopWindow(0));
        while window != 0 {
            let mut name = [0; 32];
            let long = GetClassNameW(window, &mut name, 32) as usize;
            let name = String::from_utf16_lossy(&name[..long.min(32)]);
            if ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"].contains(&name.as_str()) {
                return over;
            }
            over = Some(window);
            window = GetWindow(window, 2);
        }
        None
    }

    /// Puts a window right behind another, or where one of the two above says.
    pub fn place(window: isize, after: isize) {
        // Neither moved, nor sized, nor made the active one.
        SetWindowPos(window, after, 0, 0, 0, 0, 0x1 | 0x2 | 0x10);
    }
}

/// In front of the taskbar while whoever plays is in it, and behind what they went to otherwise.
#[cfg(windows)]
pub fn cover(window: &Window, covers: bool) {
    use system::{
        ALWAYS_ON_TOP, GetForegroundWindow, NO_LONGER, is_always_on_top, over_the_taskbar, place,
    };
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let Ok(RawWindowHandle::Win32(handle)) = window.window_handle().map(|h| h.as_raw()) else {
        return;
    };
    let own = handle.hwnd.get();
    if covers {
        // Only as far up as it has to be, so what somebody pinned over all stays there.
        let over = over_the_taskbar().filter(|w| *w != own && is_always_on_top(*w));
        place(own, ALWAYS_ON_TOP);
        if let Some(over) = over {
            place(own, over);
        }
        return;
    }
    if !is_always_on_top(own) {
        return;
    }
    place(own, NO_LONGER);
    // That alone would leave it over the window that they just went to.
    let next = GetForegroundWindow();
    if next != 0 && next != own && !is_always_on_top(next) {
        place(own, next);
    }
}

/// Elsewhere nothing lies over such a window.
#[cfg(not(windows))]
pub fn cover(_: &Window, _: bool) {}
