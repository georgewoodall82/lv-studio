//! The version table (`compat.rs`) is checked against LVGL's own API map headers.

use std::collections::BTreeMap;
use std::path::Path;

use lvs_core::compat::{Target, RENAMES, SUPPORTED};
use lvs_core::ir::{Arg, Call, Stmt};
use lvs_core::*;

/// `#define old new` pairs of every `lv_api_map_v9_*.h` of the vendored LVGL (names that LVGL kept as aliases).
fn api_map() -> BTreeMap<String, String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../third_party/lvgl/include/lvgl/api_map");
    let mut map = BTreeMap::new();
    for e in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = e.unwrap().path();
        if !path.file_name().unwrap().to_string_lossy().starts_with("lv_api_map_v9_") {
            continue;
        }
        for line in std::fs::read_to_string(&path).unwrap().lines() {
            let mut it = line.split_whitespace();
            if it.next() != Some("#define") {
                continue;
            }
            if let (Some(old), Some(new), None) = (it.next(), it.next(), it.next()) {
                if !old.contains('(') {
                    map.insert(old.to_string(), new.to_string());
                }
            }
        }
    }
    assert!(map.len() > 50, "api map not found");
    map
}

#[test]
fn rename_rows_match_lvgls_api_maps() {
    let map = api_map();
    for r in RENAMES.iter().filter(|r| !r.prefix) {
        let Some(target) = map.get(r.old) else { panic!("`{}` is not an alias in LVGL's api maps (typo?)", r.old) };
        // a chain (old -> middle -> new) points at the final name, not at the row's `new`
        let chained = RENAMES.iter().any(|o| o.old == r.new || o.new == r.old);
        assert!(chained || target == r.new, "`{}` maps to `{target}` in LVGL, the table says `{}`", r.old, r.new);
    }
}

#[test]
fn supported_versions_are_sorted_and_parse() {
    let mut last = (0, 0);
    for v in SUPPORTED {
        let t = Target::parse(v).unwrap_or_else(|| panic!("{v} does not parse"));
        assert!(t.ver > last, "SUPPORTED must be sorted oldest first");
        assert_eq!(t.label(), *v);
        last = t.ver;
    }
    assert!(Target::parse("8.3").is_none() && Target::parse("9.99").is_none() && Target::parse("x").is_none());
    assert_eq!(Target::latest().label(), *SUPPORTED.last().unwrap());
}

#[test]
fn renames_resolve_per_version() {
    let t = |v: &str| Target::parse(v).unwrap();
    assert_eq!(t("9.6").name("lv_subject_set_string"), "lv_subject_set_string");
    assert_eq!(t("9.5").name("lv_subject_set_string"), "lv_subject_copy_string");
    assert_eq!(t("9.1").name("lv_chart_set_axis_range"), "lv_chart_set_range");
    assert_eq!(t("9.2").name("lv_chart_set_axis_range"), "lv_chart_set_axis_range");
    // a chain: reverse_duration (9.2+) <- playback_duration (9.1) <- playback_time (9.0)
    assert_eq!(t("9.2").name("lv_anim_set_reverse_duration"), "lv_anim_set_reverse_duration");
    assert_eq!(t("9.1").name("lv_anim_set_reverse_duration"), "lv_anim_set_playback_duration");
    assert_eq!(t("9.0").name("lv_anim_set_reverse_duration"), "lv_anim_set_playback_time");
    // prefixes keep the tail
    assert_eq!(t("9.2").name("LV_SCREEN_LOAD_ANIM_FADE_IN"), "LV_SCR_LOAD_ANIM_FADE_IN");
    assert_eq!(t("9.3").name("LV_SCREEN_LOAD_ANIM_FADE_IN"), "LV_SCREEN_LOAD_ANIM_FADE_IN");
    // source text: only whole identifiers change
    assert_eq!(t("9.1").port_source("x = lv_chart_set_axis_range_x(a) | lv_chart_set_axis_range(b);"), "x = lv_chart_set_axis_range_x(a) | lv_chart_set_range(b);");
}

/// The IR must use the newest spelling of everything: legacy aliases would make 9.6 output warn
/// and the older versions' renames meaningless.
#[test]
fn the_ir_uses_current_names_only() {
    let map = api_map();
    let mut projects: Vec<Project> = (0..templates::EXAMPLES.len()).map(|i| templates::example(i).unwrap()).collect();
    projects.push(templates::thermostat());
    let mut seen = std::collections::BTreeSet::new();
    let mut visit = |c: &Call| {
        seen.insert(c.func.clone());
        for a in &c.args {
            if let Arg::Const(s) = a {
                for tok in s.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_')) {
                    seen.insert(tok.to_string());
                }
            }
        }
    };
    for p in &projects {
        let prog = emit::build_program(p);
        for c in &prog.theme {
            visit(c);
        }
        for st in &prog.styles {
            st.calls.iter().for_each(&mut visit);
        }
        for sc in &prog.screens {
            let handlers = sc.handlers.iter().flat_map(|h| h.body.iter());
            for s in sc.stmts.iter().chain(handlers) {
                if let Stmt::Call(c) = s {
                    visit(c);
                }
            }
        }
    }
    assert!(seen.len() > 100);
    let legacy: Vec<_> = seen.iter().filter(|n| map.contains_key(*n)).collect();
    assert!(legacy.is_empty(), "the IR uses names that LVGL only keeps as aliases: {legacy:?}");
}
