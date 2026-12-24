//! LVGL's material palette (`lv_palette_*`) and the LVGL symbol font glyphs.

/// Order of the shades inside a palette row.
pub const SHADES: [&str; 10] = [
    "lighten5", "lighten4", "lighten3", "lighten2", "lighten1", "main", "darken1", "darken2", "darken3", "darken4",
];

pub const PALETTE: &[(&str, [u32; 10])] = &[
    ("red", [0xFFEBEE, 0xFFCDD2, 0xEF9A9A, 0xE57373, 0xEF5350, 0xF44336, 0xE53935, 0xD32F2F, 0xC62828, 0xB71C1C]),
    ("pink", [0xFCE4EC, 0xF8BBD0, 0xF48FB1, 0xF06292, 0xEC407A, 0xE91E63, 0xD81B60, 0xC2185B, 0xAD1457, 0x880E4F]),
    ("purple", [0xF3E5F5, 0xE1BEE7, 0xCE93D8, 0xBA68C8, 0xAB47BC, 0x9C27B0, 0x8E24AA, 0x7B1FA2, 0x6A1B9A, 0x4A148C]),
    ("deep_purple", [0xEDE7F6, 0xD1C4E9, 0xB39DDB, 0x9575CD, 0x7E57C2, 0x673AB7, 0x5E35B1, 0x512DA8, 0x4527A0, 0x311B92]),
    ("indigo", [0xE8EAF6, 0xC5CAE9, 0x9FA8DA, 0x7986CB, 0x5C6BC0, 0x3F51B5, 0x3949AB, 0x303F9F, 0x283593, 0x1A237E]),
    ("blue", [0xE3F2FD, 0xBBDEFB, 0x90CAF9, 0x64B5F6, 0x42A5F5, 0x2196F3, 0x1E88E5, 0x1976D2, 0x1565C0, 0x0D47A1]),
    ("light_blue", [0xE1F5FE, 0xB3E5FC, 0x81D4FA, 0x4FC3F7, 0x29B6F6, 0x03A9F4, 0x039BE5, 0x0288D1, 0x0277BD, 0x01579B]),
    ("cyan", [0xE0F7FA, 0xB2EBF2, 0x80DEEA, 0x4DD0E1, 0x26C6DA, 0x00BCD4, 0x00ACC1, 0x0097A7, 0x00838F, 0x006064]),
    ("teal", [0xE0F2F1, 0xB2DFDB, 0x80CBC4, 0x4DB6AC, 0x26A69A, 0x009688, 0x00897B, 0x00796B, 0x00695C, 0x004D40]),
    ("green", [0xE8F5E9, 0xC8E6C9, 0xA5D6A7, 0x81C784, 0x66BB6A, 0x4CAF50, 0x43A047, 0x388E3C, 0x2E7D32, 0x1B5E20]),
    ("light_green", [0xF1F8E9, 0xDCEDC8, 0xC5E1A5, 0xAED581, 0x9CCC65, 0x8BC34A, 0x7CB342, 0x689F38, 0x558B2F, 0x33691E]),
    ("lime", [0xF9FBE7, 0xF0F4C3, 0xE6EE9C, 0xDCE775, 0xD4E157, 0xCDDC39, 0xC0CA33, 0xAFB42B, 0x9E9D24, 0x827717]),
    ("yellow", [0xFFFDE7, 0xFFF9C4, 0xFFF59D, 0xFFF176, 0xFFEE58, 0xFFEB3B, 0xFDD835, 0xFBC02D, 0xF9A825, 0xF57F17]),
    ("amber", [0xFFF8E1, 0xFFECB3, 0xFFE082, 0xFFD54F, 0xFFCA28, 0xFFC107, 0xFFB300, 0xFFA000, 0xFF8F00, 0xFF6F00]),
    ("orange", [0xFFF3E0, 0xFFE0B2, 0xFFCC80, 0xFFB74D, 0xFFA726, 0xFF9800, 0xFB8C00, 0xF57C00, 0xEF6C00, 0xE65100]),
    ("deep_orange", [0xFBE9E7, 0xFFCCBC, 0xFFAB91, 0xFF8A65, 0xFF7043, 0xFF5722, 0xF4511E, 0xE64A19, 0xD84315, 0xBF360C]),
    ("brown", [0xEFEBE9, 0xD7CCC8, 0xBCAAA4, 0xA1887F, 0x8D6E63, 0x795548, 0x6D4C41, 0x5D4037, 0x4E342E, 0x3E2723]),
    ("blue_grey", [0xECEFF1, 0xCFD8DC, 0xB0BEC5, 0x90A4AE, 0x78909C, 0x607D8B, 0x546E7A, 0x455A64, 0x37474F, 0x263238]),
    ("grey", [0xFAFAFA, 0xF5F5F5, 0xEEEEEE, 0xE0E0E0, 0xBDBDBD, 0x9E9E9E, 0x757575, 0x616161, 0x424242, 0x212121]),
];

/// Find the palette name/shade for an exact colour (used to emit `lv_palette_main()` calls).
pub fn palette_lookup(rgb: u32) -> Option<(&'static str, &'static str)> {
    for (name, shades) in PALETTE {
        for (i, c) in shades.iter().enumerate() {
            if *c == rgb {
                return Some((name, SHADES[i]));
            }
        }
    }
    None
}

/// `LV_SYMBOL_*` glyphs: (name, code point).
pub const SYMBOLS: &[(&str, u32)] = &[
    ("audio", 0xF001),
    ("video", 0xF008),
    ("list", 0xF00B),
    ("ok", 0xF00C),
    ("close", 0xF00D),
    ("power", 0xF011),
    ("settings", 0xF013),
    ("home", 0xF015),
    ("download", 0xF019),
    ("drive", 0xF01C),
    ("refresh", 0xF021),
    ("mute", 0xF026),
    ("volume_mid", 0xF027),
    ("volume_max", 0xF028),
    ("image", 0xF03E),
    ("tint", 0xF043),
    ("prev", 0xF048),
    ("play", 0xF04B),
    ("pause", 0xF04C),
    ("stop", 0xF04D),
    ("next", 0xF051),
    ("eject", 0xF052),
    ("left", 0xF053),
    ("right", 0xF054),
    ("plus", 0xF067),
    ("minus", 0xF068),
    ("eye_open", 0xF06E),
    ("eye_close", 0xF070),
    ("warning", 0xF071),
    ("shuffle", 0xF074),
    ("up", 0xF077),
    ("down", 0xF078),
    ("loop", 0xF079),
    ("directory", 0xF07B),
    ("upload", 0xF093),
    ("call", 0xF095),
    ("cut", 0xF0C4),
    ("copy", 0xF0C5),
    ("save", 0xF0C7),
    ("bars", 0xF0C9),
    ("envelope", 0xF0E0),
    ("charge", 0xF0E7),
    ("paste", 0xF0EA),
    ("bell", 0xF0F3),
    ("keyboard", 0xF11C),
    ("gps", 0xF124),
    ("file", 0xF15B),
    ("wifi", 0xF1EB),
    ("battery_full", 0xF240),
    ("battery_3", 0xF241),
    ("battery_2", 0xF242),
    ("battery_1", 0xF243),
    ("battery_empty", 0xF244),
    ("usb", 0xF287),
    ("bluetooth", 0xF293),
    ("trash", 0xF2ED),
    ("edit", 0xF304),
    ("backspace", 0xF55A),
    ("sd_card", 0xF7C2),
    ("new_line", 0xF8A2),
    ("bullet", 0x2022),
];

pub fn symbol_char(name: &str) -> Option<char> {
    SYMBOLS.iter().find(|(n, _)| *n == name).and_then(|(_, c)| char::from_u32(*c))
}

pub fn symbol_name(c: char) -> Option<&'static str> {
    let cp = c as u32;
    SYMBOLS.iter().find(|(_, v)| *v == cp).map(|(n, _)| *n)
}

/// Turn stored text (with private-use symbol glyphs) into an editable form with `{name}` tokens.
pub fn symbols_to_tokens(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if let Some(n) = symbol_name(ch) {
            out.push('{');
            out.push_str(n);
            out.push('}');
        } else {
            out.push(ch);
        }
    }
    out
}

/// Inverse of [`symbols_to_tokens`]: `{home}` becomes the glyph. The braces of a named glyph (`\N{home}`) stay.
pub fn tokens_to_symbols(s: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '{' && !(i >= 2 && chars[i - 2] == '\\' && chars[i - 1] == 'N') {
            if let Some(end) = chars[i + 1..].iter().position(|c| *c == '}') {
                let name: String = chars[i + 1..i + 1 + end].iter().collect();
                if let Some(c) = symbol_char(&name) {
                    out.push(c);
                    i += end + 2;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

pub fn parse_color(s: &str) -> Option<u32> {
    let t = s.trim().trim_start_matches('#').trim_start_matches("0x");
    if t.len() == 6 || t.len() == 8 {
        // Alpha, if present, is ignored (LVGL colours are opaque; use *_opa for alpha).
        u32::from_str_radix(&t[..6], 16).ok()
    } else if t.len() == 3 {
        let v = u32::from_str_radix(t, 16).ok()?;
        let (r, g, b) = ((v >> 8) & 0xF, (v >> 4) & 0xF, v & 0xF);
        Some(((r * 17) << 16) | ((g * 17) << 8) | (b * 17))
    } else {
        None
    }
}

/// Strict parser for a user-entered RGB hex colour (`#RRGGBB` or the shorthand `#RGB`).
///
/// Unlike [`parse_color`], this rejects `0x`, alpha and partially typed strings so a hex editor
/// can keep an invalid draft without committing it.
pub fn parse_hex_rgb(s: &str) -> Option<[u8; 3]> {
    let t = s.trim();
    let digits = t.strip_prefix('#').unwrap_or(t).as_bytes();
    if digits.len() != 3 && digits.len() != 6 {
        return None;
    }
    let mut nibbles = [0u8; 6];
    for (i, b) in digits.iter().enumerate() {
        nibbles[i] = match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'f' => b - b'a' + 10,
            b'A'..=b'F' => b - b'A' + 10,
            _ => return None,
        };
    }
    if digits.len() == 3 {
        Some([nibbles[0] * 17, nibbles[1] * 17, nibbles[2] * 17])
    } else {
        Some([
            nibbles[0] * 16 + nibbles[1],
            nibbles[2] * 16 + nibbles[3],
            nibbles[4] * 16 + nibbles[5],
        ])
    }
}

pub fn color_to_hex(c: u32) -> String {
    format!("#{:06X}", c & 0xFFFFFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_rgb_accepts_three_or_six_digits() {
        assert_eq!(parse_hex_rgb("#B34"), Some([0xBB, 0x33, 0x44]));
        assert_eq!(parse_hex_rgb("b34"), Some([0xBB, 0x33, 0x44]));
        assert_eq!(parse_hex_rgb(" #1a2B3c "), Some([0x1A, 0x2B, 0x3C]));
        assert_eq!(parse_hex_rgb("000000"), Some([0, 0, 0]));
        assert_eq!(parse_hex_rgb("#ffffff"), Some([0xFF, 0xFF, 0xFF]));
    }

    #[test]
    fn parse_hex_rgb_rejects_partial_and_non_rgb_text() {
        for s in ["", "#", "12", "#12", "#1234", "#12345", "#1234567", "0x123456", "#12345678", "#GGHHII", "#12 456", "red"] {
            assert_eq!(parse_hex_rgb(s), None, "unexpectedly accepted {s:?}");
        }
    }
}
