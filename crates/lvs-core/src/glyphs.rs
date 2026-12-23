//! Font glyph definitions and text glyph escapes.
//!
//! A font asset can name icon glyphs (`lightbulb` -> `U+F0643`). Labels can refer to them as
//! `\N{lightbulb}` or write the code point directly as `\U000F0643` / `\uF643`. Names are global
//! across the project's font assets. Escapes are resolved when the project is lowered to the IR,
//! so the preview and every export see the real Unicode scalar.

use std::collections::BTreeMap;

/// The canonical spelling of a code point in the project file, e.g. `U+F0643`.
pub fn format_codepoint(c: char) -> String {
    format!("U+{:04X}", c as u32)
}

/// Whether `name` can be used in `\N{name}`.
pub fn is_valid_name(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Parse a code point written as `U+F0643`, `0xF0643`, `\U000F0643` or bare hex `F0643`.
pub fn parse_codepoint(s: &str) -> Result<char, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err("enter a code point like U+F0643".into());
    }
    let lower = t.to_ascii_lowercase();
    let hex = if let Some(v) = lower.strip_prefix("u+").or_else(|| lower.strip_prefix("0x")) {
        &t[t.len() - v.len()..]
    } else if let Some(v) = lower.strip_prefix("\\u").or_else(|| lower.strip_prefix("\\u")) {
        &t[t.len() - v.len()..]
    } else {
        t
    };
    if hex.is_empty() || hex.len() > 8 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("`{s}` is not a code point like U+F0643"));
    }
    let n = u32::from_str_radix(hex, 16).map_err(|_| format!("`{s}` is not a code point like U+F0643"))?;
    if n > 0x10FFFF {
        return Err(format!("`{s}` is above U+10FFFF"));
    }
    if (0xD800..=0xDFFF).contains(&n) {
        return Err(format!("`{s}` is a surrogate code point"));
    }
    if n < 0x20 || n == 0x7F {
        return Err(format!("`{s}` is a control character"));
    }
    char::from_u32(n).ok_or_else(|| format!("`{s}` is not a valid Unicode code point"))
}

fn hex_value(c: char) -> Option<u32> {
    c.to_digit(16)
}

fn try_hex(chars: &[char], at: usize, count: usize) -> Option<char> {
    if at + count > chars.len() {
        return None;
    }
    let mut n = 0u32;
    for &c in &chars[at..at + count] {
        n = (n << 4) | hex_value(c)?;
    }
    if n > 0x10FFFF || (0xD800..=0xDFFF).contains(&n) || n < 0x20 || n == 0x7F {
        return None;
    }
    char::from_u32(n)
}

/// Resolve `\N{name}`, `\UXXXXXXXX` and `\uXXXX` in a label text. Unknown names and malformed
/// escapes are left as typed. A doubled backslash (`\\`) stays a literal backslash and does not
/// start an escape.
pub fn resolve_text(text: &str, map: &BTreeMap<String, char>) -> String {
    if !text.contains('\\') {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '\\' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        // Doubled backslash: one literal backslash, and the next character cannot start an escape.
        if chars.get(i + 1) == Some(&'\\') {
            out.push('\\');
            i += 2;
            continue;
        }
        if chars.get(i + 1) == Some(&'N') && chars.get(i + 2) == Some(&'{') {
            if let Some(rel) = chars[i + 3..].iter().position(|&c| c == '}') {
                let end = i + 3 + rel;
                let name: String = chars[i + 3..end].iter().collect();
                if let Some(&c) = map.get(&name) {
                    out.push(c);
                    i = end + 1;
                    continue;
                }
                // Unknown name: keep the whole token literal.
                for &c in &chars[i..=end] {
                    out.push(c);
                }
                i = end + 1;
                continue;
            }
        }
        if chars.get(i + 1) == Some(&'U') {
            if let Some(c) = try_hex(&chars, i + 2, 8) {
                out.push(c);
                i += 10;
                continue;
            }
        }
        if chars.get(i + 1) == Some(&'u') {
            if let Some(c) = try_hex(&chars, i + 2, 4) {
                out.push(c);
                i += 6;
                continue;
            }
        }
        out.push('\\');
        i += 1;
    }
    out
}

/// The distinct unknown `\N{name}` tokens in `text` (for validation warnings), in order.
pub fn unknown_names(text: &str, map: &BTreeMap<String, char>) -> Vec<String> {
    let mut out = Vec::new();
    if !text.contains('\\') {
        return out;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '\\' {
            i += 1;
            continue;
        }
        if chars.get(i + 1) == Some(&'\\') {
            i += 2;
            continue;
        }
        if chars.get(i + 1) == Some(&'N') && chars.get(i + 2) == Some(&'{') {
            if let Some(rel) = chars[i + 3..].iter().position(|&c| c == '}') {
                let end = i + 3 + rel;
                let name: String = chars[i + 3..end].iter().collect();
                if !map.contains_key(&name) && !out.contains(&name) {
                    out.push(name);
                }
                i = end + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// The glyph names usable in a project, dropping invalid entries rather than failing; validation
/// reports those separately.
pub fn glyph_map(assets: &[crate::model::Asset]) -> BTreeMap<String, char> {
    let mut map = BTreeMap::new();
    for a in assets.iter().filter(|a| a.kind == "font") {
        for g in &a.glyphs {
            if !is_valid_name(&g.name) || map.contains_key(&g.name) {
                continue;
            }
            if let Ok(c) = parse_codepoint(&g.code) {
                map.insert(g.name.clone(), c);
            }
        }
    }
    map
}
