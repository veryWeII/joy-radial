#[cfg(target_os = "windows")]
use windows::Win32::{
    Foundation::POINT,
    System::SystemInformation::GetTickCount,
    UI::{
        Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
        WindowsAndMessaging::GetCursorPos,
    },
};

#[derive(Debug, Clone, Copy)]
pub struct IdleSnapshot {
    pub idle_ms: u32,
    pub idle_seconds: u32,
    pub break_active: bool,
}

#[derive(Debug, Default)]
pub struct IdleSampler {
    #[cfg(target_os = "windows")]
    last_pos: Option<POINT>,
    last_dw_time: Option<u32>,
    consecutive_small_active: u8,
}

impl IdleSampler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset_break_filter(&mut self) {
        self.consecutive_small_active = 0;
        self.last_dw_time = None;
        #[cfg(target_os = "windows")]
        {
            let mut pt = POINT { x: 0, y: 0 };
            if unsafe { GetCursorPos(&mut pt) }.is_ok() {
                self.last_pos = Some(pt);
            }
        }
    }

    #[cfg(target_os = "windows")]
    pub fn sample(&mut self) -> IdleSnapshot {
        let mut lii = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        let has_input_info = unsafe { GetLastInputInfo(&mut lii) }.as_bool();
        let (idle_ms, input_changed) = if has_input_info {
            let now = unsafe { GetTickCount() };
            let elapsed = now.wrapping_sub(lii.dwTime);
            let changed = self.last_dw_time.map_or(true, |prev| prev != lii.dwTime);
            self.last_dw_time = Some(lii.dwTime);
            (elapsed, changed)
        } else {
            (0, false)
        };

        let mut pt = POINT { x: 0, y: 0 };
        let moved_significant = if unsafe { GetCursorPos(&mut pt) }.is_ok() {
            let sig = self.last_pos.map_or(false, |prev| {
                let dx = (pt.x - prev.x) as i64;
                let dy = (pt.y - prev.y) as i64;
                dx * dx + dy * dy > 16
            });
            self.last_pos = Some(pt);
            sig
        } else {
            false
        };

        let raw_active = idle_ms < 1500;
        let break_active = if !raw_active {
            self.consecutive_small_active = 0;
            false
        } else if moved_significant {
            self.consecutive_small_active = 2;
            true
        } else if input_changed {
            self.consecutive_small_active = self.consecutive_small_active.saturating_add(1);
            self.consecutive_small_active >= 2
        } else {
            false
        };

        IdleSnapshot {
            idle_ms,
            idle_seconds: idle_ms / 1000,
            break_active,
        }
    }

    #[cfg(not(target_os = "windows"))]
    pub fn sample(&mut self) -> IdleSnapshot {
        let _ = (&self.last_dw_time, &self.consecutive_small_active);
        IdleSnapshot {
            idle_ms: 0,
            idle_seconds: 0,
            break_active: false,
        }
    }
}
