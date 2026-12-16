use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub struct LocalDateTime {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
}

impl LocalDateTime {
    pub fn date_key(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn time_hhmm(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    pub fn month_day_hhmm(self) -> String {
        format!(
            "{:02}-{:02} {:02}:{:02}",
            self.month, self.day, self.hour, self.minute
        )
    }
}

/// Dynamically load a Windows system Chinese UI font without embedding font files into the `.exe`.
/// Priority: Microsoft YaHei (`msyh.ttc`, `msyh.ttf`) -> SimHei (`simhei.ttf`).
pub fn load_system_chinese_font() -> Option<Vec<u8>> {
    let candidates = [
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyh.ttf",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\msyhbd.ttc",
    ];

    for path in candidates {
        if Path::new(path).exists() {
            if let Ok(bytes) = std::fs::read(path) {
                if !bytes.is_empty() {
                    return Some(bytes);
                }
            }
        }
    }

    None
}

/// Reads Windows 10/11 registry `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme`.
/// Returns `Some(true)` for Light mode, `Some(false)` for Dark mode, or `None` if unavailable.
#[cfg(windows)]
pub fn detect_windows_light_theme() -> Option<bool> {
    use std::ffi::c_void;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(
            hkey: *mut c_void,
            lp_sub_key: *const u16,
            lp_value: *const u16,
            dw_flags: u32,
            pdw_type: *mut u32,
            pv_data: *mut c_void,
            pcb_data: *mut u32,
        ) -> i32;
    }

    // Matches Windows SDK: ((HKEY)(ULONG_PTR)((LONG)0x80000001))
    let hkey_current_user = (0x8000_0001u32 as i32 as isize) as *mut c_void;
    const RRF_RT_REG_DWORD: u32 = 0x0000_0010;

    let subkey: Vec<u16> =
        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
            .encode_utf16()
            .collect();
    let value_name: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();

    let mut data: u32 = 1;
    let mut data_size: u32 = std::mem::size_of::<u32>() as u32;

    let status = unsafe {
        RegGetValueW(
            hkey_current_user,
            subkey.as_ptr(),
            value_name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast::<c_void>(),
            &mut data_size,
        )
    };

    if status == 0 {
        Some(data != 0)
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn detect_windows_light_theme() -> Option<bool> {
    None
}

/// Returns current local date and time using Win32 `GetLocalTime` (zero extra crates).
#[cfg(windows)]
pub fn local_time_now() -> LocalDateTime {
    #[repr(C)]
    struct SystemTime {
        w_year: u16,
        w_month: u16,
        w_day_of_week: u16,
        w_day: u16,
        w_hour: u16,
        w_minute: u16,
        w_second: u16,
        w_milliseconds: u16,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
    }

    let mut st = SystemTime {
        w_year: 2026,
        w_month: 1,
        w_day_of_week: 0,
        w_day: 1,
        w_hour: 0,
        w_minute: 0,
        w_second: 0,
        w_milliseconds: 0,
    };

    unsafe {
        GetLocalTime(&mut st);
    }

    LocalDateTime {
        year: st.w_year,
        month: st.w_month,
        day: st.w_day,
        hour: st.w_hour,
        minute: st.w_minute,
    }
}

#[cfg(not(windows))]
pub fn local_time_now() -> LocalDateTime {
    LocalDateTime {
        year: 2026,
        month: 1,
        day: 1,
        hour: 0,
        minute: 0,
    }
}
