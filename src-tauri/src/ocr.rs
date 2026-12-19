//! OCR nativ prin Windows.Media.Ocr (WinRT), in proces: fara PowerShell, fara
//! fisiere temporare. Foloseste pachetele OCR instalate in Windows (aceleasi
//! limbi ca in varianta Electron).
use serde::Serialize;
use windows::core::HSTRING;
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine as WinOcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

pub const OCR_TAGS: [(&str, &str); 9] = [
    ("en", "en-US"),
    ("de", "de-DE"),
    ("fr", "fr-FR"),
    ("es", "es-ES"),
    ("pt", "pt-BR"),
    ("ru", "ru-RU"),
    ("ja", "ja-JP"),
    ("ko", "ko-KR"),
    ("th", "th-TH"),
];

pub fn tag_for(lang: &str) -> &'static str {
    OCR_TAGS.iter().find(|(code, _)| *code == lang).map(|(_, tag)| *tag).unwrap_or("en-US")
}

#[derive(Clone, Debug, Serialize, Default)]
pub struct OcrLine {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Clone, Debug, Default)]
pub struct OcrOutput {
    pub ok: bool,
    pub engine: String,
    pub error: Option<String>,
    pub lines: Vec<OcrLine>,
}

impl OcrOutput {
    fn fail(msg: impl Into<String>) -> Self {
        Self { ok: false, engine: String::new(), error: Some(msg.into()), lines: Vec::new() }
    }
}

fn err_text(e: windows::core::Error) -> String {
    format!("OCR error: {}", e.message())
}

fn init_thread() {
    // sigur de apelat repetat; "already initialised" / changed mode nu sunt erori pentru noi
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
}

struct Engine {
    engine: WinOcrEngine,
    used: String,
}

fn create_engine(want_tag: &str) -> Result<Engine, String> {
    // Motorul cerut (limba jocului). Fallback: engleza, apoi profilul utilizatorului,
    // apoi orice motor instalat (exact ca in varianta PowerShell).
    if let Ok(lang) = Language::CreateLanguage(&HSTRING::from(want_tag)) {
        if let Ok(engine) = WinOcrEngine::TryCreateFromLanguage(&lang) {
            return Ok(Engine { engine, used: want_tag.to_string() });
        }
    }
    if want_tag != "en-US" {
        if let Ok(lang) = Language::CreateLanguage(&HSTRING::from("en-US")) {
            if let Ok(engine) = WinOcrEngine::TryCreateFromLanguage(&lang) {
                return Ok(Engine { engine, used: "en-US".to_string() });
            }
        }
    }
    if let Ok(engine) = WinOcrEngine::TryCreateFromUserProfileLanguages() {
        return Ok(Engine { engine, used: "profile".to_string() });
    }
    if let Ok(list) = WinOcrEngine::AvailableRecognizerLanguages() {
        let mut first: Option<(WinOcrEngine, String)> = None;
        for l in &list {
            if let Ok(tag) = l.LanguageTag() {
                if let Ok(engine) = WinOcrEngine::TryCreateFromLanguage(&l) {
                    first = Some((engine, tag.to_string()));
                    break;
                }
            }
        }
        if let Some((engine, used)) = first {
            return Ok(Engine { engine, used });
        }
    }
    Err("No OCR engine".into())
}

pub fn available_languages() -> Vec<String> {
    init_thread();
    let mut out = Vec::new();
    if let Ok(list) = WinOcrEngine::AvailableRecognizerLanguages() {
        for l in &list {
            if let Ok(tag) = l.LanguageTag() {
                out.push(tag.to_string());
            }
        }
    }
    out
}

/// Health-check (butonul "Check OCR"): engine disponibil + limbile OCR instalate.
pub fn health() -> (bool, Vec<String>) {
    init_thread();
    let langs = available_languages();
    let engine = WinOcrEngine::TryCreateFromUserProfileLanguages().is_ok() || !langs.is_empty();
    (engine, langs)
}

pub fn is_installed(lang: &str) -> bool {
    if lang == "en" {
        return true;
    }
    let prefix = lang.to_lowercase();
    available_languages().iter().any(|t| t.to_lowercase().starts_with(&prefix))
}

fn clean_text(s: &str) -> String {
    let replaced: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    replaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn round1(v: f32) -> f64 {
    ((v as f64) * 10.0).round() / 10.0
}

/// Recunoaste textul dintr-o imagine BGRA8 (top-down, alpha 255).
/// Coordonatele intoarse sunt in pixelii imaginii originale.
pub fn recognize_bgra(bgra: &[u8], width: u32, height: u32, lang: &str) -> OcrOutput {
    if width == 0 || height == 0 || bgra.len() < (width as usize) * (height as usize) * 4 {
        return OcrOutput::fail("empty image");
    }
    init_thread();
    let want = tag_for(lang);
    let eng = match create_engine(want) {
        Ok(e) => e,
        Err(e) => return OcrOutput::fail(e),
    };

    // Windows OCR are o limita de dimensiune; peste ea micsoram si scalem cutiile inapoi.
    let max_dim = WinOcrEngine::MaxImageDimension().unwrap_or(4096).max(64);
    let mut pixels: Vec<u8> = bgra.to_vec();
    let (w, h, factor) = if width.max(height) > max_dim {
        let s = max_dim as f32 / width.max(height) as f32;
        let nw = ((width as f32) * s).round().max(1.0) as u32;
        let nh = ((height as f32) * s).round().max(1.0) as u32;
        let img = image::RgbaImage::from_raw(width, height, bgra_to_rgba(bgra, width, height))
            .unwrap_or_else(|| image::RgbaImage::new(width, height));
        let small = image::imageops::resize(&img, nw, nh, image::imageops::FilterType::Triangle);
        pixels = rgba_to_bgra(small.as_raw());
        (nw, nh, width as f32 / nw as f32)
    } else {
        (width, height, 1.0)
    };

    let run = (|| -> Result<Vec<OcrLine>, String> {
        let writer = DataWriter::new().map_err(err_text)?;
        writer.WriteBytes(&pixels).map_err(err_text)?;
        let buffer = writer.DetachBuffer().map_err(err_text)?;
        let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
            &buffer,
            BitmapPixelFormat::Bgra8,
            w as i32,
            h as i32,
            BitmapAlphaMode::Premultiplied,
        )
        .map_err(err_text)?;
        let result = eng.engine.RecognizeAsync(&bitmap).map_err(err_text)?.join().map_err(err_text)?;
        let mut lines = Vec::new();
        let win_lines = result.Lines().map_err(err_text)?;
        for line in &win_lines {
            let mut min_x = f32::MAX;
            let mut min_y = f32::MAX;
            let mut max_x = f32::MIN;
            let mut max_y = f32::MIN;
            let mut any = false;
            let words = line.Words().map_err(err_text)?;
            for wd in &words {
                if let Ok(r) = wd.BoundingRect() {
                    any = true;
                    min_x = min_x.min(r.X);
                    min_y = min_y.min(r.Y);
                    max_x = max_x.max(r.X + r.Width);
                    max_y = max_y.max(r.Y + r.Height);
                }
            }
            let text = clean_text(&line.Text().map_err(err_text)?.to_string());
            if text.is_empty() {
                continue;
            }
            let (x, y, x2, y2) = if any {
                (round1(min_x) * factor as f64, round1(min_y) * factor as f64, round1(max_x) * factor as f64, round1(max_y) * factor as f64)
            } else {
                (0.0, 0.0, 0.0, 0.0)
            };
            lines.push(OcrLine { text, x, y, x2, y2 });
        }
        Ok(lines)
    })();

    match run {
        Ok(lines) => OcrOutput { ok: true, engine: eng.used, error: None, lines },
        Err(e) => OcrOutput::fail(e),
    }
}

fn bgra_to_rgba(bgra: &[u8], width: u32, height: u32) -> Vec<u8> {
    let n = (width as usize) * (height as usize);
    let mut out = vec![0u8; n * 4];
    for i in 0..n {
        let s = i * 4;
        out[s] = bgra[s + 2];
        out[s + 1] = bgra[s + 1];
        out[s + 2] = bgra[s];
        out[s + 3] = 255;
    }
    out
}

fn rgba_to_bgra(rgba: &[u8]) -> Vec<u8> {
    let mut out = rgba.to_vec();
    for px in out.chunks_exact_mut(4) {
        px.swap(0, 2);
        px[3] = 255;
    }
    out
}
