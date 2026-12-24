//! Float variables. LVGL gets them as integer subjects holding thousandths: steps like 0.2 add up exactly, and no
//! `LV_USE_FLOAT` or recent LVGL is needed (a float subject needs both). This module converts between the two and
//! formats the labels bound to them.

/// Subject units per 1.0.
pub const SCALE: i64 = 1000;
/// The largest magnitude a float variable can hold (an `int32_t` of thousandths).
pub const LIMIT: f64 = 2_000_000.0;

pub fn thousandths(v: f64) -> i64 {
    (v.clamp(-LIMIT, LIMIT) * SCALE as f64).round() as i64
}

/// `v` as it is stored: rounded to thousandths.
pub fn round(v: f64) -> f64 {
    thousandths(v) as f64 / SCALE as f64
}

/// The printf format of a label bound to a float variable: integer and text conversions become float ones, a bare
/// `%f` becomes `%g` ("as short as it goes"), and a `%` that starts no conversion is escaped.
pub fn label_format(fmt: &str) -> String {
    let c: Vec<char> = fmt.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] != '%' {
            out.push(c[i]);
            i += 1;
            continue;
        }
        if c.get(i + 1) == Some(&'%') {
            out.push_str("%%");
            i += 2;
            continue;
        }
        let Some(n) = crate::ops::printf_spec_len(&c[i..]) else {
            out.push_str("%%");
            i += 1;
            continue;
        };
        let flags: String = c[i + 1..i + n - 1].iter().filter(|c| **c != 'l').collect();
        match c[i + n - 1] {
            'd' | 'i' | 'u' => out.push_str(&format!("%{}.0f", flags.split('.').next().unwrap_or(""))),
            'f' | 'g' if flags.contains('.') => out.push_str(&format!("%{flags}{}", c[i + n - 1])),
            _ => out.push_str(&format!("%{flags}g")),
        }
        i += n;
    }
    out
}

/// What a label shows for `value` thousandths with a format from [`label_format`]: the same as `ui_format_float` in
/// the generated C helpers (widths and flags are not applied).
pub fn format(fmt: &str, value: i64) -> String {
    let mut c = fmt.chars().peekable();
    let mut out = String::new();
    while let Some(ch) = c.next() {
        if ch != '%' {
            out.push(ch);
            continue;
        }
        if c.next_if_eq(&'%').is_some() {
            out.push('%');
            continue;
        }
        let mut places: Option<usize> = None;
        for s in c.by_ref() {
            match s {
                'f' | 'g' => break,
                '.' => places = Some(0),
                '0'..='9' => places = places.map(|p| (p * 10 + s as usize - '0' as usize).min(9)),
                _ => {}
            }
        }
        let shown = places.unwrap_or(3).min(3);
        let step = 10u64.pow(3 - shown as u32);
        let magnitude = (value.unsigned_abs() + step / 2) / step;
        let one = 10u64.pow(shown as u32);
        if value < 0 && magnitude != 0 {
            out.push('-');
        }
        out.push_str(&(magnitude / one).to_string());
        if shown > 0 {
            let fraction = format!("{:0shown$}", magnitude % one);
            let fraction = if places.is_none() { fraction.trim_end_matches('0') } else { &fraction };
            if !fraction.is_empty() {
                out.push('.');
                out.push_str(fraction);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_add_up_exactly() {
        let mut v = 0;
        for _ in 0..3 {
            v += thousandths(0.2);
        }
        assert_eq!(v, 600);
        assert_eq!(format("%g", v), "0.6");
    }

    #[test]
    fn label_formats() {
        assert_eq!(label_format("%d °C"), "%.0f °C");
        assert_eq!(label_format("%s / %f / %.2f"), "%g / %g / %.2f");
        assert_eq!(label_format("100% sure %%"), "100%% sure %%");
        assert_eq!(format(&label_format("%d%%"), 21_500), "22%");
        assert_eq!(format("%.1f °C", 21_000), "21.0 °C");
        assert_eq!(format("%g", 21_000), "21");
        assert_eq!(format("%g", -500), "-0.5");
        assert_eq!(format("%.0f", -400), "0");
        assert_eq!(format("%.2f", 2_005), "2.01");
        assert_eq!(format("%.5f", 1_250), "1.250");
    }
}
