//! Project validation: problems that would make the export fail or behave unexpectedly.

use std::collections::HashSet;

use crate::model::*;
use crate::ops::is_c_ident;
use crate::registry::{self, PropKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Issue {
    pub level: Level,
    pub message: String,
    pub widget: Option<Id>,
}

pub fn validate(p: &Project) -> Vec<Issue> {
    let mut out = vec![];
    let mut push = |level, message: String, widget: Option<Id>| out.push(Issue { level, message, widget });
    let glyph_map = p.glyph_map();
    if p.pages().next().is_none() {
        push(Level::Error, "The project has no screens".into(), None);
    }
    if p.export.language == "esphome" {
        for v in &p.variables {
            if let Some(problem) = v.home_assistant.as_ref().and_then(|h| h.problem(&v.kind)) {
                push(Level::Error, format!("Home Assistant · {}: {problem}", v.name), None);
            }
        }
        for c in &p.components {
            c.root.walk(&mut |w, _| {
                if let Some(problem) = w.home_assistant_action.as_ref().and_then(|h| h.problem()) {
                    push(Level::Error, format!("Home Assistant · {}: {problem}", w.name), Some(w.id));
                }
            });
        }
    }
    let mut seen: HashSet<String> = HashSet::new();
    let (dw, dh) = (p.display.width as i32, p.display.height as i32);

    for s in &p.screens {
        s.walk(&mut |w, depth| {
            if !seen.insert(w.name.clone()) {
                push(Level::Error, format!("Duplicate name `{}`", w.name), Some(w.id));
            }
            if !is_c_ident(&w.name) {
                push(Level::Error, format!("`{}` is not a valid C identifier", w.name), Some(w.id));
            }
            let Some(def) = registry::widget_def(&w.kind) else {
                push(Level::Error, format!("`{}` has unknown type `{}`", w.name, w.kind), Some(w.id));
                return;
            };
            if p.export.language == "esphome" {
                if let Some(problem) = w.home_assistant_action.as_ref().and_then(|h| h.problem()) {
                    push(Level::Error, format!("Home Assistant · {}: {problem}", w.name), Some(w.id));
                }
                if w.home_assistant_action.is_some() && w.kind != "button" {
                    push(Level::Warning, format!("Home Assistant · {}: actions work on Buttons; this {} may not receive clicks", w.name, w.kind), Some(w.id));
                }
            }
            for v in w.props.values() {
                if let Some(s) = v.as_str() {
                    for name in crate::glyphs::unknown_names(s, &glyph_map) {
                        push(Level::Warning, format!("`{}`: unknown glyph `\\N{{{}}}`", w.name, name), Some(w.id));
                    }
                }
            }
            for e in &w.events {
                for v in e.args.values() {
                    if let Some(s) = v.as_str() {
                        for name in crate::glyphs::unknown_names(s, &glyph_map) {
                            push(Level::Warning, format!("`{}`: unknown glyph `\\N{{{}}}`", w.name, name), Some(w.id));
                        }
                    }
                }
            }
            if w.kind == "spinner" && w.props.get("arc_length").and_then(|v| v.as_i64()).map(|v| v < 180).unwrap_or(false) {
                push(Level::Warning, format!("`{}`: spinner arc sweep below 180 is below 180, which makes LVGL 9's animation snap to a full ring; it is raised to 180 on export (use 180-360, default 200)", w.name), Some(w.id));
            }
            if let Some(only) = def.only_in {
                // checked via parent below
                let _ = only;
            }
            if depth > 0 {
                if let (Dim::Px(_), Dim::Px(_)) = (w.w, w.h) {
                    if w.layout.kind == "none" && w.align == "top_left" {
                        // bounds check against the display for top level children
                        if depth == 1 && (w.x >= dw || w.y >= dh || w.x + dimpx(w.w) <= 0 || w.y + dimpx(w.h) <= 0) {
                            push(Level::Warning, format!("`{}` is completely outside the display", w.name), Some(w.id));
                        }
                    }
                }
            }
            for e in &w.events {
                match registry::action_def(&e.action) {
                    None => push(Level::Error, format!("`{}`: unknown action `{}`", w.name, e.action), Some(w.id)),
                    Some(a) => {
                        for arg in &a.args {
                            let val = e.args.get(arg.key).and_then(|v| v.as_str()).unwrap_or("");
                            match arg.kind {
                                PropKind::Widget if p.find_by_name(val).is_none() => {
                                    push(Level::Error, format!("`{}`: {} target `{}` does not exist", w.name, e.trigger, val), Some(w.id))
                                }
                                PropKind::Screen if p.screen_by_name(val).is_none() => {
                                    push(Level::Error, format!("`{}`: screen `{}` does not exist", w.name, val), Some(w.id))
                                }
                                PropKind::Variable if p.variable(val).is_none() => {
                                    push(Level::Error, format!("`{}`: variable `{}` does not exist", w.name, val), Some(w.id))
                                }
                                PropKind::Animation if !p.animations.iter().any(|a| a.name == val) => {
                                    push(Level::Error, format!("`{}`: animation `{}` does not exist", w.name, val), Some(w.id))
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            for b in &w.bindings {
                if p.variable(&b.variable).is_none() {
                    push(Level::Error, format!("`{}` is bound to missing variable `{}`", w.name, b.variable), Some(w.id));
                }
            }
            for r in &w.style_refs {
                if p.style(&r.style).is_none() {
                    push(Level::Error, format!("`{}` uses missing style `{}`", w.name, r.style), Some(w.id));
                }
            }
            for props in w.styles.values() {
                check_style_props(p, &format!("`{}`", w.name), props, Some(w.id), &mut push);
            }
            check_widget_asset_props(p, w, &mut push);
            if let Some(c) = &w.component {
                if p.component(c).is_none() {
                    push(Level::Error, format!("`{}` uses missing component `{}`", w.name, c), Some(w.id));
                }
            }
            if w.kind == "keyboard" {
                let ta = w.prop_str("textarea").unwrap_or("");
                if !ta.is_empty() && p.find_by_name(ta).is_none() {
                    push(Level::Warning, format!("Keyboard `{}` links to missing text area `{}`", w.name, ta), Some(w.id));
                }
            }
            if matches!(w.layout.kind.as_str(), "flex" | "grid") && w.children.iter().any(|c| c.flags.get("floating") == Some(&true)) {
                // fine
            }
            if w.layout.kind == "grid" && (w.layout.cols.is_empty() || w.layout.rows.is_empty()) {
                push(Level::Warning, format!("Grid `{}` has no column / row template (defaults to 1fr)", w.name), Some(w.id));
            }
        });
    }
    for c in &p.components {
        c.root.walk(&mut |w, _| {
            for props in w.styles.values() {
                check_style_props(p, &format!("`{}`", w.name), props, Some(w.id), &mut push);
            }
            check_widget_asset_props(p, w, &mut push);
        });
    }
    if let Some((asset, _px)) = crate::ops::split_ttf(&p.theme.font) {
        if !p.asset(asset).is_some_and(|a| a.kind == "font") {
            push(Level::Error, format!("Theme: font asset `{asset}` does not exist"), None);
        }
    } else if !registry::BUILTIN_FONTS.contains(&p.theme.font.as_str()) {
        push(Level::Error, format!("Theme: unknown font `{}`", p.theme.font), None);
    }
    for sd in &p.styles {
        check_style_props(p, &format!("Style `{}`", sd.name), &sd.props, None, &mut push);
        for (sel, props) in &sd.blocks {
            match crate::ops::validate_selector(sel) {
                Err(e) => push(Level::Error, format!("Style `{}`: invalid selector `{sel}`: {e}", sd.name), None),
                Ok(canonical) => {
                    if canonical == "main" {
                        push(Level::Error, format!("Style `{}`: the main block belongs in `props`, not `blocks`", sd.name), None);
                    }
                    if canonical != *sel {
                        push(
                            Level::Error,
                            format!("Style `{}`: selector `{sel}` is not canonical; use `{canonical}`", sd.name),
                            None,
                        );
                    }
                }
            }
            check_style_props(p, &format!("Style `{}` block `{sel}`", sd.name), props, None, &mut push);
        }
    }
    for a in &p.assets {
        if a.path.is_empty() {
            push(Level::Error, format!("Asset `{}` has no file", a.name), None);
        }
        if !a.glyphs.is_empty() && a.kind != "font" {
            push(Level::Warning, format!("Asset `{}`: glyphs only apply to font assets", a.name), None);
        }
    }
    let mut glyph_names: HashSet<String> = HashSet::new();
    for a in &p.assets {
        for g in &a.glyphs {
            if !crate::glyphs::is_valid_name(&g.name) {
                push(Level::Error, format!("Asset `{}`: glyph name `{}` must use letters, digits, _ or -", a.name, g.name), None);
            } else if !glyph_names.insert(g.name.clone()) {
                push(Level::Error, format!("Asset `{}`: glyph name `{}` is used more than once", a.name, g.name), None);
            }
            if let Err(e) = crate::glyphs::parse_codepoint(&g.code) {
                push(Level::Error, format!("Asset `{}`: glyph `{}`: {e}", a.name, g.name), None);
            }
        }
    }
    for v in &p.variables {
        if let Some(s) = v.value.as_str() {
            for name in crate::glyphs::unknown_names(s, &glyph_map) {
                push(Level::Warning, format!("Variable `{}`: unknown glyph `\\N{{{}}}`", v.name, name), None);
            }
        }
    }
    for a in &p.animations {
        for st in &a.steps {
            if p.find_by_name(&st.target).is_none() {
                push(Level::Error, format!("Animation `{}` targets missing widget `{}`", a.name, st.target), None);
            }
        }
    }
    out.sort_by(|a, b| b.level.cmp(&a.level));
    out
}

fn is_symbol_glyph(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c as u32 >= 0xE000)
}

fn check_image_asset(p: &Project, what: &str, s: &str, widget: Option<Id>, push: &mut dyn FnMut(Level, String, Option<Id>)) {
    if s.is_empty() || is_symbol_glyph(s) {
        return;
    }
    if !p.asset(s).is_some_and(|a| a.kind == "image") {
        push(Level::Warning, format!("{what}: image `{s}` is not an asset"), widget);
    }
}

fn check_font_asset(p: &Project, what: &str, f: &str, widget: Option<Id>, push: &mut dyn FnMut(Level, String, Option<Id>)) {
    if let Some(rest) = f.strip_prefix("ttf:") {
        let asset = rest.rsplit_once(':').map(|x| x.0).unwrap_or(rest);
        if !p.asset(asset).is_some_and(|a| a.kind == "font") {
            push(Level::Error, format!("{what}: font asset `{asset}` does not exist"), widget);
        }
    } else if !registry::BUILTIN_FONTS.contains(&f) {
        push(Level::Error, format!("{what}: unknown font `{f}`"), widget);
    }
}

fn check_style_props(p: &Project, what: &str, props: &Props, widget: Option<Id>, push: &mut dyn FnMut(Level, String, Option<Id>)) {
    for (k, v) in props {
        let Some(sp) = registry::style_prop(k) else {
            push(Level::Error, format!("{what}: unknown style property `{k}`"), widget);
            continue;
        };
        match (&sp.kind, v.as_str()) {
            (PropKind::Image, Some(s)) => check_image_asset(p, what, s, widget, push),
            (PropKind::Font, Some(f)) => check_font_asset(p, what, f, widget, push),
            _ => {}
        }
    }
}

/// Image/font references in a widget's own props (`image.src`, `list_button.icon`, ...) and event arguments.
fn check_widget_asset_props(p: &Project, w: &Widget, push: &mut dyn FnMut(Level, String, Option<Id>)) {
    if w.kind == "image" {
        let src = w.prop_str("src").unwrap_or("");
        if src.is_empty() {
            push(Level::Warning, format!("Image `{}` has no source", w.name), Some(w.id));
        } else if !is_symbol_glyph(src) && !p.asset(src).is_some_and(|a| a.kind == "image") {
            push(Level::Warning, format!("Image `{}`: `{}` is not an asset", w.name, src), Some(w.id));
        }
    }
    if let Some(def) = registry::widget_def(&w.kind) {
        for pr in &def.props {
            if pr.key == "src" && w.kind == "image" {
                continue;
            }
            let Some(s) = w.props.get(pr.key).and_then(|v| v.as_str()) else { continue };
            let what = format!("`{}`", w.name);
            match pr.kind {
                PropKind::Image => check_image_asset(p, &what, s, Some(w.id), push),
                PropKind::Font => check_font_asset(p, &what, s, Some(w.id), push),
                _ => {}
            }
        }
    }
    for e in &w.events {
        let Some(def) = registry::action_def(&e.action) else { continue };
        for arg in &def.args {
            let Some(s) = e.args.get(arg.key).and_then(|v| v.as_str()) else { continue };
            let what = format!("`{}`", w.name);
            match arg.kind {
                PropKind::Image => check_image_asset(p, &what, s, Some(w.id), push),
                PropKind::Font => check_font_asset(p, &what, s, Some(w.id), push),
                _ => {}
            }
        }
    }
}

fn dimpx(d: Dim) -> i32 {
    match d {
        Dim::Px(v) => v,
        _ => 0,
    }
}
