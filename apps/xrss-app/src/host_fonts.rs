use std::io::Read;
use std::path::{Path, PathBuf};
#[cfg(target_os = "android")]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
#[cfg(target_os = "android")]
use std::time::Duration;

use serde::{Deserialize, Serialize};
#[cfg(target_os = "android")]
use tokio::sync::{Notify, oneshot};

const MAX_HOST_FONT_BYTES: u64 = 48 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostSystemFontFaceDto {
    pub slot: usize,
    pub family_index: usize,
    pub css_format: String,
    pub variable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<u16>,
}

#[derive(Debug, Clone)]
pub enum HostSystemFontSource {
    File(PathBuf),
    Memory(Arc<[u8]>),
}

#[derive(Debug, Clone)]
pub struct HostSystemFontEntry {
    pub source: HostSystemFontSource,
    pub mime_type: &'static str,
    pub dto: HostSystemFontFaceDto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SfntHeaderInspection {
    pub mime_type: &'static str,
    pub css_format: &'static str,
    pub variable: bool,
}

pub fn inspect_font_header_bytes(buf: &[u8]) -> Option<SfntHeaderInspection> {
    if buf.len() < 12 {
        return None;
    }
    let magic = &buf[0..4];
    let (mime_type, css_format, sfnt_offset) = match magic {
        [0x00, 0x01, 0x00, 0x00] | b"true" | b"typ1" => ("font/ttf", "truetype", Some(0usize)),
        b"OTTO" => ("font/otf", "opentype", Some(0usize)),
        b"ttcf" => {
            if buf.len() < 16 {
                return None;
            }
            let count = u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]) as usize;
            let first_offset = if count > 0 {
                u32::from_be_bytes([buf[12], buf[13], buf[14], buf[15]]) as usize
            } else {
                0
            };
            ("font/collection", "truetype", Some(first_offset))
        }
        b"wOFF" => ("font/woff", "woff", None),
        b"wOF2" => ("font/woff2", "woff2", None),
        _ => return None,
    };

    let mut variable = false;
    if let Some(base) = sfnt_offset
        && base.saturating_add(12) <= buf.len()
    {
        let num_tables = u16::from_be_bytes([buf[base + 4], buf[base + 5]]) as usize;
        for i in 0..num_tables.min(128) {
            let rec = base.saturating_add(12).saturating_add(i.saturating_mul(16));
            if rec.saturating_add(4) > buf.len() {
                break;
            }
            if &buf[rec..rec + 4] == b"fvar" {
                variable = true;
                break;
            }
        }
    }

    Some(SfntHeaderInspection {
        mime_type,
        css_format,
        variable,
    })
}

pub fn inspect_system_font_file(path: &Path) -> Option<SfntHeaderInspection> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || !(16..=MAX_HOST_FONT_BYTES).contains(&meta.len()) {
        return None;
    }
    let mut file = std::fs::File::open(path).ok()?;
    let mut header = [0u8; 2048];
    let n = file.read(&mut header).ok()?;
    inspect_font_header_bytes(&header[..n])
}

pub fn should_skip_stock_cjk_collection(path: &Path, ttc_index: i32) -> bool {
    if ttc_index > 0 {
        return true;
    }
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".ttc")
        && (lower.starts_with("notosanscjk") || lower.starts_with("notoserifcjk"))
}

#[cfg(target_os = "android")]
type AndroidProbeFn = Arc<dyn Fn(oneshot::Sender<Vec<HostSystemFontEntry>>) + Send + Sync>;

#[derive(Default)]
struct HostFontsBridgeInner {
    fonts: RwLock<Vec<HostSystemFontEntry>>,
    #[cfg(target_os = "android")]
    attached: AtomicBool,
    #[cfg(target_os = "android")]
    initial_probe_done: AtomicBool,
    #[cfg(target_os = "android")]
    ready: Notify,
    #[cfg(target_os = "android")]
    android_probe: RwLock<Option<AndroidProbeFn>>,
}

#[derive(Clone, Default)]
pub struct HostFontsBridge {
    inner: Arc<HostFontsBridgeInner>,
}

impl HostFontsBridge {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_fonts(&self, fonts: Vec<HostSystemFontEntry>) {
        if let Ok(mut guard) = self.inner.fonts.write() {
            *guard = fonts;
        }
    }

    pub fn font_dtos(&self) -> Vec<HostSystemFontFaceDto> {
        self.inner
            .fonts
            .read()
            .map(|g| g.iter().map(|e| e.dto.clone()).collect())
            .unwrap_or_default()
    }

    pub fn get_font(&self, slot: usize) -> Option<HostSystemFontEntry> {
        self.inner
            .fonts
            .read()
            .ok()
            .and_then(|g| g.get(slot).cloned())
    }

    #[cfg(target_os = "android")]
    pub async fn query_font_dtos(&self) -> Vec<HostSystemFontFaceDto> {
        let cached = self.font_dtos();
        if !cached.is_empty() {
            return cached;
        }
        if self.inner.attached.load(Ordering::Acquire)
            && !self.inner.initial_probe_done.load(Ordering::Acquire)
        {
            let notified = self.inner.ready.notified();
            if !self.inner.initial_probe_done.load(Ordering::Acquire) {
                let _ = tokio::time::timeout(Duration::from_millis(800), notified).await;
            }
            let after_init = self.font_dtos();
            if !after_init.is_empty() {
                return after_init;
            }
        }
        let probe_fn = self.inner.android_probe.read().ok().and_then(|g| g.clone());
        let Some(probe_fn) = probe_fn else {
            return Vec::new();
        };

        let (tx, rx) = oneshot::channel();
        probe_fn(tx);
        if let Ok(Ok(fonts)) = tokio::time::timeout(Duration::from_millis(600), rx).await
            && !fonts.is_empty()
        {
            self.set_fonts(fonts);
        }
        self.font_dtos()
    }

    #[cfg(not(target_os = "android"))]
    pub async fn query_font_dtos(&self) -> Vec<HostSystemFontFaceDto> {
        self.font_dtos()
    }

    #[cfg(target_os = "android")]
    pub fn attach_window(&self, window: &tauri::WebviewWindow) {
        self.inner.attached.store(true, Ordering::Release);
        let inner = Arc::clone(&self.inner);
        let res = window.with_webview(move |wv| {
            let jni_handle = wv.jni_handle();
            let init_inner = Arc::clone(&inner);
            jni_handle.exec(move |env, _activity, _webview| {
                let fonts = probe_android_default_fonts(env);
                if !fonts.is_empty()
                    && let Ok(mut guard) = init_inner.fonts.write()
                {
                    *guard = fonts;
                }
                init_inner.initial_probe_done.store(true, Ordering::Release);
                init_inner.ready.notify_waiters();
            });

            let probe_fn: AndroidProbeFn = Arc::new(move |reply_tx| {
                jni_handle.exec(move |env, _activity, _webview| {
                    let fonts = probe_android_default_fonts(env);
                    let _ = reply_tx.send(fonts);
                });
            });
            if let Ok(mut guard) = inner.android_probe.write() {
                *guard = Some(probe_fn);
            }
        });
        if res.is_err() {
            self.inner.initial_probe_done.store(true, Ordering::Release);
            self.inner.ready.notify_waiters();
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn attach_window(&self, _window: &tauri::WebviewWindow) {}
}

#[cfg(target_os = "android")]
fn clear_jni_exception(env: &mut jni::JNIEnv<'_>) {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
}

#[cfg(target_os = "android")]
enum ShapedAndroidFont {
    File(PathBuf, SfntHeaderInspection),
    Memory(Arc<[u8]>, SfntHeaderInspection),
}

#[cfg(target_os = "android")]
impl ShapedAndroidFont {
    fn info(&self) -> SfntHeaderInspection {
        match self {
            Self::File(_, info) | Self::Memory(_, info) => *info,
        }
    }

    fn into_source(self) -> HostSystemFontSource {
        match self {
            Self::File(path, _) => HostSystemFontSource::File(path),
            Self::Memory(bytes, _) => HostSystemFontSource::Memory(bytes),
        }
    }

    fn clone_source(&self) -> HostSystemFontSource {
        match self {
            Self::File(path, _) => HostSystemFontSource::File(path.clone()),
            Self::Memory(bytes, _) => HostSystemFontSource::Memory(Arc::clone(bytes)),
        }
    }

    fn same_underlying(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::File(a, _), Self::File(b, _)) => a == b,
            (Self::Memory(a, _), Self::Memory(b, _)) => {
                a.len() == b.len() && a.get(..64) == b.get(..64)
            }
            _ => false,
        }
    }
}

#[cfg(target_os = "android")]
fn read_font_direct_buffer(
    env: &mut jni::JNIEnv<'_>,
    font: &jni::objects::JObject<'_>,
) -> Option<(Arc<[u8]>, SfntHeaderInspection)> {
    use jni::objects::JByteBuffer;

    let buf_obj = env
        .call_method(font, "getBuffer", "()Ljava/nio/ByteBuffer;", &[])
        .and_then(|v| v.l())
        .ok()?;
    if buf_obj.is_null() {
        return None;
    }
    let jbuf = JByteBuffer::from(buf_obj);
    let ptr = env.get_direct_buffer_address(&jbuf).ok()?;
    let cap = env.get_direct_buffer_capacity(&jbuf).ok()?;
    if ptr.is_null() || !(16..=MAX_HOST_FONT_BYTES as usize).contains(&cap) {
        return None;
    }
    // SAFETY: `Font.getBuffer()` returns a read-only direct ByteBuffer backed by Android's
    // mmap'd Minikin font asset valid for the lifetime of `font` in this frame.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, cap) };
    let info = inspect_font_header_bytes(&bytes[..cap.min(2048)])?;
    Some((Arc::from(bytes), info))
}

#[cfg(target_os = "android")]
fn shape_typeface_fonts(env: &mut jni::JNIEnv<'_>, typeface_field: &str) -> Vec<ShapedAndroidFont> {
    use jni::objects::{JString, JValue};

    let mut resolved: Vec<ShapedAndroidFont> = Vec::new();
    let step = (|| -> jni::errors::Result<()> {
        let typeface = env
            .get_static_field(
                "android/graphics/Typeface",
                typeface_field,
                "Landroid/graphics/Typeface;",
            )?
            .l()?;
        if typeface.is_null() {
            return Ok(());
        }
        let paint = env.new_object("android/graphics/Paint", "()V", &[])?;
        let _ = env.call_method(
            &paint,
            "setTypeface",
            "(Landroid/graphics/Typeface;)Landroid/graphics/Typeface;",
            &[(&typeface).into()],
        )?;

        let sample = env.new_string("Ag中")?;
        let glyphs = env
            .call_static_method(
                "android/graphics/text/TextRunShaper",
                "shapeTextRun",
                "(Ljava/lang/CharSequence;IIIIFFZLandroid/graphics/Paint;)Landroid/graphics/text/PositionedGlyphs;",
                &[
                    (&sample).into(),
                    JValue::Int(0),
                    JValue::Int(3),
                    JValue::Int(0),
                    JValue::Int(3),
                    JValue::Float(0.0),
                    JValue::Float(0.0),
                    JValue::Bool(0),
                    (&paint).into(),
                ],
            )?
            .l()?;
        if glyphs.is_null() {
            return Ok(());
        }

        let count = env.call_method(&glyphs, "glyphCount", "()I", &[])?.i()?;
        for idx in 0..count.clamp(0, 8) {
            let font = env
                .call_method(
                    &glyphs,
                    "getFont",
                    "(I)Landroid/graphics/fonts/Font;",
                    &[JValue::Int(idx)],
                )?
                .l()?;
            if font.is_null() {
                continue;
            }
            let ttc_index = env
                .call_method(&font, "getTtcIndex", "()I", &[])
                .and_then(|v| v.i())
                .unwrap_or(0);
            clear_jni_exception(env);
            if ttc_index > 0 {
                continue;
            }

            let file_obj = env
                .call_method(&font, "getFile", "()Ljava/io/File;", &[])
                .and_then(|v| v.l())
                .unwrap_or_default();
            clear_jni_exception(env);

            let mut candidate: Option<ShapedAndroidFont> = None;
            if !file_obj.is_null()
                && let Ok(path_obj) = env
                    .call_method(&file_obj, "getAbsolutePath", "()Ljava/lang/String;", &[])
                    .and_then(|v| v.l())
                && !path_obj.is_null()
            {
                let jstr = JString::from(path_obj);
                if let Ok(raw) = env.get_string(&jstr) {
                    let raw_path = raw.to_string_lossy().into_owned();
                    if !raw_path.is_empty() {
                        let pb = PathBuf::from(raw_path);
                        if should_skip_stock_cjk_collection(&pb, ttc_index) {
                            continue;
                        }
                        if let Some(info) = inspect_system_font_file(&pb) {
                            candidate = Some(ShapedAndroidFont::File(pb, info));
                        }
                    }
                }
            }
            clear_jni_exception(env);

            if candidate.is_none() {
                candidate = read_font_direct_buffer(env, &font)
                    .map(|(bytes, info)| ShapedAndroidFont::Memory(bytes, info));
                clear_jni_exception(env);
            }

            if let Some(found) = candidate
                && !resolved
                    .iter()
                    .any(|existing| existing.same_underlying(&found))
            {
                resolved.push(found);
                if resolved.len() >= 3 {
                    break;
                }
            }
        }
        Ok(())
    })();

    if step.is_err() {
        clear_jni_exception(env);
    }
    resolved
}

#[cfg(target_os = "android")]
fn detect_android_default_fonts(
    env: &mut jni::JNIEnv<'_>,
    sdk_int: i32,
) -> Vec<HostSystemFontEntry> {
    let mut entries: Vec<HostSystemFontEntry> = Vec::new();

    if sdk_int >= 31 {
        let regular_kept = shape_typeface_fonts(env, "DEFAULT");
        let bold_kept = shape_typeface_fonts(env, "DEFAULT_BOLD");

        for (family_index, reg_font) in regular_kept.into_iter().enumerate() {
            let reg_info = reg_font.info();
            let distinct_bold = if !reg_info.variable {
                bold_kept
                    .get(family_index)
                    .filter(|bf| !bf.same_underlying(&reg_font))
            } else {
                None
            };
            let has_distinct_bold = distinct_bold.is_some();

            let slot = entries.len();
            entries.push(HostSystemFontEntry {
                source: reg_font.into_source(),
                mime_type: reg_info.mime_type,
                dto: HostSystemFontFaceDto {
                    slot,
                    family_index,
                    css_format: reg_info.css_format.to_string(),
                    variable: reg_info.variable,
                    weight: has_distinct_bold.then_some(400),
                },
            });

            if let Some(bold_font) = distinct_bold {
                let bold_info = bold_font.info();
                let bold_slot = entries.len();
                entries.push(HostSystemFontEntry {
                    source: bold_font.clone_source(),
                    mime_type: bold_info.mime_type,
                    dto: HostSystemFontFaceDto {
                        slot: bold_slot,
                        family_index,
                        css_format: bold_info.css_format.to_string(),
                        variable: bold_info.variable,
                        weight: Some(700),
                    },
                });
            }
        }
    }

    if entries.is_empty() {
        for (family_index, candidate) in [
            "/data/system/theme/fonts/Roboto-Regular.ttf",
            "/data/system/theme/fonts/DroidSansFallback.ttf",
        ]
        .into_iter()
        .enumerate()
        {
            let path = PathBuf::from(candidate);
            if let Some(info) = inspect_system_font_file(&path) {
                let slot = entries.len();
                entries.push(HostSystemFontEntry {
                    source: HostSystemFontSource::File(path),
                    mime_type: info.mime_type,
                    dto: HostSystemFontFaceDto {
                        slot,
                        family_index,
                        css_format: info.css_format.to_string(),
                        variable: info.variable,
                        weight: None,
                    },
                });
            }
        }
    }

    entries
}

#[cfg(target_os = "android")]
fn probe_android_default_fonts(env: &mut jni::JNIEnv<'_>) -> Vec<HostSystemFontEntry> {
    let sdk_int = env
        .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")
        .and_then(|v| v.i())
        .unwrap_or(0);
    clear_jni_exception(env);
    let fonts = detect_android_default_fonts(env, sdk_int);
    clear_jni_exception(env);
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_sfnt_variable_table_and_skips_stock_cjk_collections() {
        let mut ttf = vec![0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0, 0, 0, 0, 0, 0];
        ttf.extend_from_slice(b"fvar");
        ttf.extend_from_slice(&[0u8; 12]);
        let info = inspect_font_header_bytes(&ttf).expect("valid ttf header");
        assert_eq!(info.mime_type, "font/ttf");
        assert_eq!(info.css_format, "truetype");
        assert!(info.variable);

        let mut otf = b"OTTO\x00\x01\x00\x00\x00\x00\x00\x00".to_vec();
        otf.extend_from_slice(b"CFF ");
        otf.extend_from_slice(&[0u8; 12]);
        let otf_info = inspect_font_header_bytes(&otf).expect("valid otf header");
        assert_eq!(otf_info.mime_type, "font/otf");
        assert_eq!(otf_info.css_format, "opentype");
        assert!(!otf_info.variable);

        assert!(should_skip_stock_cjk_collection(
            Path::new("/system/fonts/NotoSansCJK-Regular.ttc"),
            0
        ));
        assert!(should_skip_stock_cjk_collection(
            Path::new("/system/fonts/CustomCollection.ttc"),
            2
        ));
        assert!(!should_skip_stock_cjk_collection(
            Path::new("/system/fonts/MapleMono-NF-CN-Regular.ttf"),
            0
        ));
    }
}
