//! Asset handling: decoding images and converting them to LVGL's native pixel formats.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::model::{Asset, Project};

pub struct Pixels {
    pub w: u32,
    pub h: u32,
    /// RGBA8, row-major.
    pub rgba: Vec<u8>,
}

impl Pixels {
    pub fn has_alpha(&self) -> bool {
        self.rgba.chunks_exact(4).any(|p| p[3] != 255)
    }
}

/// An image converted to an LVGL colour format.
pub struct Dsc {
    pub cf: &'static str,
    pub w: u32,
    pub h: u32,
    pub stride: u32,
    pub data: Vec<u8>,
}

pub const IMAGE_FORMATS: &[(&str, &str)] = &[
    ("auto", "Auto (from display)"),
    ("argb8888", "ARGB8888 (32 bit, alpha)"),
    ("rgb565", "RGB565 (16 bit)"),
    ("rgb565a8", "RGB565 + A8 (24 bit, alpha)"),
    ("rgb888", "RGB888 (24 bit)"),
    ("l8", "L8 (8 bit gray)"),
    ("a8", "A8 (8 bit alpha only)"),
];

pub fn resolve_path(base: Option<&Path>, asset_path: &str) -> PathBuf {
    let p = Path::new(asset_path);
    if p.is_absolute() {
        p.to_path_buf()
    } else if let Some(b) = base {
        b.join(p)
    } else {
        p.to_path_buf()
    }
}

pub fn load_pixels(path: &Path) -> Result<Pixels, String> {
    let bytes = crate::vfs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let img = image::load_from_memory(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    let rgba = img.to_rgba8();
    Ok(Pixels { w: rgba.width(), h: rgba.height(), rgba: rgba.into_raw() })
}

/// The largest width or height an image asset can be scaled to.
pub const MAX_IMAGE_SIDE: u32 = 4096;

/// The pixels of an image asset: its file, scaled to [`Asset::size`] when one is set.
pub fn load_asset_pixels(path: &Path, size: Option<[u32; 2]>) -> Result<Pixels, String> {
    let px = load_pixels(path)?;
    Ok(match size {
        Some([w, h]) if (w, h) != (px.w, px.h) => scale_pixels(&px, w.clamp(1, MAX_IMAGE_SIDE), h.clamp(1, MAX_IMAGE_SIDE)),
        _ => px,
    })
}

/// Resample to `w` x `h`. Colours are weighted by their alpha, so that what is behind transparent pixels (often
/// black) does not bleed into the edges.
fn scale_pixels(px: &Pixels, w: u32, h: u32) -> Pixels {
    let premultiplied: Vec<f32> = px
        .rgba
        .chunks_exact(4)
        .flat_map(|p| {
            let a = p[3] as f32 / 255.0;
            [p[0] as f32 / 255.0 * a, p[1] as f32 / 255.0 * a, p[2] as f32 / 255.0 * a, a]
        })
        .collect();
    let img = image::Rgba32FImage::from_raw(px.w, px.h, premultiplied).expect("four values per pixel");
    let out = image::imageops::resize(&img, w, h, image::imageops::FilterType::Lanczos3);
    let byte = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    let rgba = out
        .pixels()
        .flat_map(|p| {
            let [r, g, b, a] = p.0;
            let k = if a > 0.0 { 1.0 / a } else { 0.0 };
            [byte(r * k), byte(g * k), byte(b * k), byte(a)]
        })
        .collect();
    Pixels { w, h, rgba }
}

/// A width and height from one of the two, in the proportions of `from`.
pub fn keep_aspect(from: (u32, u32), w: Option<u32>, h: Option<u32>) -> [u32; 2] {
    let other = |n: u32, of: u32, to: u32| ((n as u64 * to as u64 + of as u64 / 2) / of.max(1) as u64).clamp(1, MAX_IMAGE_SIDE as u64) as u32;
    match (w, h) {
        (Some(w), Some(h)) => [w, h],
        (Some(w), None) => [w, other(w, from.0, from.1)],
        (None, Some(h)) => [other(h, from.1, from.0), h],
        (None, None) => [from.0, from.1],
    }
}

/// The file name an image asset is exported under when its file is copied: the file's own, with the size added when
/// the picture is scaled (two assets may share a file at different sizes).
pub fn export_name(a: &Asset) -> String {
    let path = Path::new(&a.path);
    let part = |s: Option<&std::ffi::OsStr>| s.map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    match a.size {
        None => part(path.file_name()),
        Some([w, h]) => {
            let ext = part(path.extension());
            // GIF and WebP are only read, a scaled copy of one is a PNG
            let ext = if matches!(ext.to_lowercase().as_str(), "jpg" | "jpeg" | "bmp") { ext } else { "png".into() };
            format!("{}_{w}x{h}.{ext}", part(path.file_stem()))
        }
    }
}

/// The contents of the file [`export_name`] names: the asset's file, or the scaled picture encoded again.
pub fn export_bytes(path: &Path, a: &Asset) -> Result<Vec<u8>, String> {
    if a.size.is_none() {
        return crate::vfs::read(path).map_err(|e| format!("{}: {e}", path.display()));
    }
    let px = load_asset_pixels(path, a.size)?;
    let format = image::ImageFormat::from_path(export_name(a)).map_err(|e| e.to_string())?;
    let img = image::DynamicImage::ImageRgba8(image::RgbaImage::from_raw(px.w, px.h, px.rgba).expect("four bytes per pixel"));
    let img = if format == image::ImageFormat::Jpeg { image::DynamicImage::ImageRgb8(img.to_rgb8()) } else { img };
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, format).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(out.into_inner())
}

/// Write `bytes` into `dir` as `filename` for an asset to use. A different file that already has the name is left
/// alone (another asset, or an undo step, may need it): the new one gets a numbered name. Returns where it ended up.
pub fn store_asset_file(dir: &Path, filename: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let name = Path::new(filename).file_name().ok_or_else(|| format!("`{filename}` is not a file name"))?;
    let (stem, ext) = (Path::new(name).file_stem().unwrap_or(name).to_string_lossy().to_string(), Path::new(name).extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default());
    crate::vfs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut target = dir.join(name);
    let mut n = 2;
    while crate::vfs::exists(&target) {
        if crate::vfs::read(&target).is_ok_and(|old| old == bytes) {
            return Ok(target);
        }
        target = dir.join(format!("{stem}-{n}{ext}"));
        n += 1;
    }
    crate::vfs::write(&target, bytes).map_err(|e| format!("{}: {e}", target.display()))?;
    Ok(target)
}

pub fn image_dimensions(path: &Path) -> Option<(u32, u32)> {
    let bytes = crate::vfs::read(path).ok()?;
    image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?.into_dimensions().ok()
}

/// Pick a concrete format for `auto`.
pub fn effective_format(fmt: &str, px: &Pixels, display_cf: &str) -> &'static str {
    match fmt {
        "argb8888" => "argb8888",
        "rgb565" => "rgb565",
        "rgb565a8" => "rgb565a8",
        "rgb888" => "rgb888",
        "l8" => "l8",
        "a8" => "a8",
        _ => {
            let low = display_cf.to_lowercase();
            if px.has_alpha() {
                if low.contains("565") {
                    "rgb565a8"
                } else {
                    "argb8888"
                }
            } else if low.contains("565") {
                "rgb565"
            } else {
                "rgb888"
            }
        }
    }
}

pub fn convert(px: &Pixels, fmt: &str, display_cf: &str) -> Dsc {
    let fmt = effective_format(fmt, px, display_cf);
    let (w, h) = (px.w, px.h);
    let n = (w * h) as usize;
    let mut data = Vec::new();
    let (cf, stride) = match fmt {
        "argb8888" => {
            data.reserve(n * 4);
            for p in px.rgba.chunks_exact(4) {
                data.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
            }
            ("LV_COLOR_FORMAT_ARGB8888", w * 4)
        }
        "rgb565" => {
            data.reserve(n * 2);
            for p in px.rgba.chunks_exact(4) {
                let v = (((p[0] as u16) >> 3) << 11) | (((p[1] as u16) >> 2) << 5) | ((p[2] as u16) >> 3);
                data.extend_from_slice(&v.to_le_bytes());
            }
            ("LV_COLOR_FORMAT_RGB565", w * 2)
        }
        "rgb565a8" => {
            data.reserve(n * 3);
            for p in px.rgba.chunks_exact(4) {
                let v = (((p[0] as u16) >> 3) << 11) | (((p[1] as u16) >> 2) << 5) | ((p[2] as u16) >> 3);
                data.extend_from_slice(&v.to_le_bytes());
            }
            for p in px.rgba.chunks_exact(4) {
                data.push(p[3]);
            }
            ("LV_COLOR_FORMAT_RGB565A8", w * 2)
        }
        "rgb888" => {
            data.reserve(n * 3);
            for p in px.rgba.chunks_exact(4) {
                data.extend_from_slice(&[p[2], p[1], p[0]]);
            }
            ("LV_COLOR_FORMAT_RGB888", w * 3)
        }
        "l8" => {
            for p in px.rgba.chunks_exact(4) {
                data.push(((p[0] as u32 * 54 + p[1] as u32 * 183 + p[2] as u32 * 19) >> 8) as u8);
            }
            ("LV_COLOR_FORMAT_L8", w)
        }
        _ => {
            for p in px.rgba.chunks_exact(4) {
                data.push(p[3]);
            }
            ("LV_COLOR_FORMAT_A8", w)
        }
    };
    Dsc { cf, w, h, stride, data }
}

fn hex_array(out: &mut String, data: &[u8]) {
    for (i, b) in data.iter().enumerate() {
        if i % 24 == 0 {
            out.push_str("\n  ");
        }
        let _ = write!(out, "0x{:02x},", b);
    }
    out.push('\n');
}

/// C source for an `lv_image_dsc_t` named `var`.
pub fn image_c_source(var: &str, dsc: &Dsc, lvgl_include: &str) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "/* Generated by LV Studio. Image `{var}` {}x{} {} */", dsc.w, dsc.h, dsc.cf);
    let _ = writeln!(s, "#include \"{lvgl_include}\"\n");
    s.push_str("#ifndef LV_ATTRIBUTE_MEM_ALIGN\n#define LV_ATTRIBUTE_MEM_ALIGN\n#endif\n\n");
    let _ = write!(s, "static const LV_ATTRIBUTE_MEM_ALIGN uint8_t {var}_map[] = {{");
    hex_array(&mut s, &dsc.data);
    s.push_str("};\n\n");
    let _ = writeln!(s, "const lv_image_dsc_t {var} = {{");
    let _ = writeln!(s, "  .header.magic = LV_IMAGE_HEADER_MAGIC,");
    let _ = writeln!(s, "  .header.cf = {},", dsc.cf);
    let _ = writeln!(s, "  .header.flags = 0,");
    let _ = writeln!(s, "  .header.w = {},", dsc.w);
    let _ = writeln!(s, "  .header.h = {},", dsc.h);
    let _ = writeln!(s, "  .header.stride = {},", dsc.stride);
    let _ = writeln!(s, "  .data_size = sizeof({var}_map),");
    let _ = writeln!(s, "  .data = {var}_map,");
    s.push_str("};\n");
    s
}

pub fn blob_c_source(var: &str, data: &[u8]) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "/* Generated by LV Studio. Binary asset `{var}` ({} bytes) */", data.len());
    s.push_str("#include <stdint.h>\n#include <stddef.h>\n\n");
    let _ = write!(s, "const uint8_t {var}[] = {{");
    hex_array(&mut s, data);
    s.push_str("};\n");
    let _ = writeln!(s, "const size_t {var}_len = {};", data.len());
    s
}

/// Where an asset of a project lives on disk.
pub fn asset_file(p: &Project, base: Option<&Path>, a: &Asset) -> PathBuf {
    let _ = p;
    resolve_path(base, &a.path)
}

/// Guess the asset kind from a file extension.
pub fn kind_for_path(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref() {
        Some("ttf") | Some("otf") => "font",
        _ => "image",
    }
}

/// Copy the project's asset files into `<new_dir>/assets` and point the assets at the copies, so they keep working
/// when the project file moves from `old_dir` to `new_dir`. Returns the names of assets that could not be copied.
pub fn relocate(project: &mut crate::model::Project, old_dir: Option<&Path>, new_dir: &Path) -> Vec<String> {
    let mut failed = vec![];
    if old_dir == Some(new_dir) {
        return failed;
    }
    let target_dir = new_dir.join("assets");
    for i in 0..project.assets.len() {
        let src = resolve_path(old_dir, &project.assets[i].path);
        let Some(fname) = src.file_name().map(|f| f.to_os_string()) else { continue };
        if crate::vfs::exists(&src) && crate::vfs::create_dir_all(&target_dir).is_ok() {
            let dst = target_dir.join(&fname);
            if dst == src || crate::vfs::copy(&src, &dst).is_ok() {
                project.assets[i].path = format!("assets/{}", fname.to_string_lossy());
                continue;
            }
        }
        failed.push(project.assets[i].name.clone());
    }
    failed
}
