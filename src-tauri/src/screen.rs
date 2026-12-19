//! Captura ecranului + fereastra activa + work area monitor, prin Win32/GDI.
//! Inlocuieste desktopCapturer + procesul PowerShell "fg helper" din Electron.
use base64::Engine as _;
use std::ffi::c_void;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits, GetMonitorInfoW,
    MonitorFromPoint, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS,
    HGDIOBJ, MONITORINFO, MONITOR_DEFAULTTONEAREST, SRCCOPY,
};
use windows::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
};
use windows::core::PWSTR;

#[derive(Clone, Debug)]
pub struct Shot {
    pub width: u32,
    pub height: u32,
    /// BGRA top-down, alpha = 255
    pub bgra: Vec<u8>,
}

impl Shot {
    pub fn to_rgba_image(&self) -> image::RgbaImage {
        let mut rgba = vec![0u8; self.bgra.len()];
        for (i, px) in self.bgra.chunks_exact(4).enumerate() {
            let o = i * 4;
            rgba[o] = px[2];
            rgba[o + 1] = px[1];
            rgba[o + 2] = px[0];
            rgba[o + 3] = 255;
        }
        image::RgbaImage::from_raw(self.width, self.height, rgba).unwrap_or_else(|| image::RgbaImage::new(self.width.max(1), self.height.max(1)))
    }
}

/// Capteaza un dreptunghi din ecran (coordonate fizice in spatiul virtual al desktopului).
pub fn capture_rect(x: i32, y: i32, width: i32, height: i32) -> Result<Shot, String> {
    if width <= 0 || height <= 0 {
        return Err("empty capture".into());
    }
    if width > 16384 || height > 16384 {
        return Err("capture too large".into());
    }
    unsafe {
        let hdc_screen = GetDC(None);
        if hdc_screen.is_invalid() {
            return Err("GetDC failed".into());
        }
        let hdc_mem = CreateCompatibleDC(Some(hdc_screen));
        if hdc_mem.is_invalid() {
            ReleaseDC(None, hdc_screen);
            return Err("CreateCompatibleDC failed".into());
        }
        let hbmp = CreateCompatibleBitmap(hdc_screen, width, height);
        if hbmp.is_invalid() {
            let _ = DeleteDC(hdc_mem);
            ReleaseDC(None, hdc_screen);
            return Err("CreateCompatibleBitmap failed".into());
        }
        let old = SelectObject(hdc_mem, HGDIOBJ(hbmp.0));
        let blt = BitBlt(hdc_mem, 0, 0, width, height, Some(hdc_screen), x, y, SRCCOPY | CAPTUREBLT);

        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = width;
        bmi.bmiHeader.biHeight = -height; // top-down
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;
        let mut buf = vec![0u8; (width as usize) * (height as usize) * 4];
        let lines = GetDIBits(
            hdc_mem,
            hbmp,
            0,
            height as u32,
            Some(buf.as_mut_ptr() as *mut c_void),
            &mut bmi,
            DIB_RGB_COLORS,
        );

        let _ = SelectObject(hdc_mem, old);
        let _ = DeleteObject(HGDIOBJ(hbmp.0));
        let _ = DeleteDC(hdc_mem);
        ReleaseDC(None, hdc_screen);

        if blt.is_err() || lines == 0 {
            return Err("capture failed (BitBlt/GetDIBits)".into());
        }
        for px in buf.chunks_exact_mut(4) {
            px[3] = 255;
        }
        Ok(Shot { width: width as u32, height: height as u32, bgra: buf })
    }
}

/// PNG data URL din captura (pentru preview-uri in renderer).
pub fn png_data_url(shot: &Shot) -> String {
    let img = shot.to_rgba_image();
    let mut png: Vec<u8> = Vec::new();
    let enc = image::codecs::png::PngEncoder::new(&mut png);
    use image::ImageEncoder;
    if enc.write_image(img.as_raw(), shot.width, shot.height, image::ExtendedColorType::Rgba8).is_err() {
        return String::new();
    }
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(&png))
}

#[derive(Clone, Debug, Default)]
pub struct FgInfo {
    pub process: String,
    pub title: String,
}

fn wide_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

/// Fereastra activa: numele procesului + titlul (inlocuieste Read-Fg din PowerShell).
pub fn foreground_info() -> Option<FgInfo> {
    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let mut title_buf = [0u16; 512];
        let tlen = GetWindowTextW(hwnd, &mut title_buf);
        let title = if tlen > 0 { wide_to_string(&title_buf[..tlen as usize]) } else { String::new() };
        let mut process = String::new();
        if pid != 0 {
            if let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                let mut buf = [0u16; 512];
                let mut size: u32 = buf.len() as u32;
                if QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut size).is_ok() {
                    let full = wide_to_string(&buf[..size as usize]);
                    let file = full.rsplit(['\\', '/']).next().unwrap_or(&full);
                    process = file.trim_end_matches(".exe").trim_end_matches(".EXE").to_string();
                }
                let _ = CloseHandle(handle);
            }
        }
        Some(FgInfo { process, title })
    }
}

/// jocul = Path of Exile / Path of Exile 2 (standalone sau Steam)
pub fn is_game_window(fg: &FgInfo) -> bool {
    let p = fg.process.to_lowercase();
    let t = fg.title.to_lowercase();
    p.contains("pathofexile") || p.contains("poe") || t.contains("path of exile")
}

struct GameWinSearch {
    best: Option<(i32, i32, i32, i32)>,
    best_area: i64,
}

extern "system" fn enum_game_window(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
    unsafe {
        let data = &mut *(lparam.0 as *mut GameWinSearch);
        if !IsWindowVisible(hwnd).as_bool() {
            return windows::core::BOOL(1);
        }
        let mut buf = [0u16; 256];
        let len = GetWindowTextW(hwnd, &mut buf);
        if len <= 0 {
            return windows::core::BOOL(1);
        }
        let title = wide_to_string(&buf[..len as usize]).to_lowercase();
        if !title.contains("path of exile") {
            return windows::core::BOOL(1);
        }
        let mut rc = RECT::default();
        if GetWindowRect(hwnd, &mut rc).is_ok() {
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;
            let area = (w as i64) * (h as i64);
            if w > 200 && h > 150 && area > data.best_area {
                data.best = Some((rc.left, rc.top, w, h));
                data.best_area = area;
            }
        }
        windows::core::BOOL(1)
    }
}

/// Dreptunghiul ferestrei jocului (Path of Exile / Path of Exile 2), daca e deschisa.
pub fn game_window_rect() -> Option<(i32, i32, i32, i32)> {
    let mut data = GameWinSearch { best: None, best_area: 0 };
    unsafe {
        let _ = EnumWindows(Some(enum_game_window), LPARAM(&mut data as *mut GameWinSearch as isize));
    }
    data.best
}

/// DPI-ul real (actualizat la schimbarea scaling-ului Windows) al monitorului care contine punctul dat.
/// Intoarce factorul fizic/CSS (ex. 1.25 pentru 125%).
pub fn dpi_scale_at(x: i32, y: i32) -> Option<f64> {
    use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    unsafe {
        let hmon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        if hmon.0.is_null() {
            return None;
        }
        let mut dx: u32 = 0;
        let mut dy: u32 = 0;
        if GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy).is_ok() && dx > 0 {
            Some(dx as f64 / 96.0)
        } else {
            None
        }
    }
}

/// Work area (fara taskbar) a monitorului care contine punctul dat, in pixeli fizici.
pub fn work_area_at(x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let hmon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        if hmon.0.is_null() {
            return None;
        }
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if !GetMonitorInfoW(hmon, &mut mi).as_bool() {
            return None;
        }
        let rc = mi.rcWork;
        Some((rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top))
    }
}
