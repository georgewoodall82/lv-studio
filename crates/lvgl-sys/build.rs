//! Builds the vendored LVGL, generates raw bindings with bindgen and then derives a
//! name-based dynamic dispatcher (used by the LV Studio simulator) from those bindings.

use std::collections::HashMap;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use quote::ToTokens;
use syn::{Expr, ForeignItem, Item, ReturnType};

fn collect_c_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let p = entry.unwrap().path();
        if p.is_dir() {
            collect_c_files(&p, out);
        } else if p.extension().map(|e| e == "c").unwrap_or(false) {
            out.push(p);
        }
    }
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    // Not `canonicalize()`: on Windows that returns a `\\?\` verbatim path, which cl.exe (through cc-rs) cannot use.
    let lvgl = std::path::absolute(manifest.join("../../third_party/lvgl")).expect("third_party/lvgl missing");
    assert!(lvgl.join("lvgl.h").exists(), "third_party/lvgl is missing: {}", lvgl.display());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    println!("cargo:rerun-if-changed=lv_conf.h");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=wrapper.h");

    // ---- compile LVGL --------------------------------------------------
    let mut files = Vec::new();
    collect_c_files(&lvgl.join("src"), &mut files);
    let mut cc = cc::Build::new();
    cc.files(&files)
        .include(&lvgl)
        .include(&manifest)
        .define("LV_CONF_INCLUDE_SIMPLE", None)
        .warnings(false)
        .debug(false)
        .flag_if_supported("-w")
        .flag_if_supported("-fno-strict-aliasing");
    cc.compile("lvgl");

    // ---- bindgen -------------------------------------------------------
    let bindings_path = out.join("bindings.rs");
    let bindings = bindgen::Builder::default()
        .header(manifest.join("wrapper.h").to_str().unwrap())
        .clang_arg(format!("-I{}", lvgl.display()))
        .clang_arg(format!("-I{}", manifest.display()))
        .clang_arg("-DLV_CONF_INCLUDE_SIMPLE")
        // clang's default for wasm targets is hidden symbols, and bindgen skips functions that are not visible
        .clang_arg("-fvisibility=default")
        .allowlist_function("lv_.*")
        .allowlist_type("lv_.*")
        .allowlist_var("lv_.*")
        .allowlist_var("LV_.*")
        .default_enum_style(bindgen::EnumVariation::Consts)
        .prepend_enum_name(false)
        .layout_tests(false)
        .derive_default(true)
        .generate_comments(false)
        .size_t_is_usize(true)
        .generate()
        .expect("bindgen failed");
    bindings.write_to_file(&bindings_path).unwrap();

    // ---- derive dispatcher --------------------------------------------
    let src = fs::read_to_string(&bindings_path).unwrap();
    let file = syn::parse_file(&src).expect("parse bindings");

    let mut aliases: HashMap<String, String> = HashMap::new();
    let mut structs: Vec<String> = Vec::new();
    let mut consts: Vec<(String, i128)> = Vec::new();
    let mut statics: Vec<String> = Vec::new();
    let mut funcs: Vec<syn::ForeignItemFn> = Vec::new();

    fn lit_int(e: &Expr) -> Option<i128> {
        match e {
            Expr::Lit(l) => match &l.lit {
                syn::Lit::Int(i) => i.base10_parse::<i128>().ok(),
                syn::Lit::Bool(b) => Some(b.value as i128),
                _ => None,
            },
            Expr::Unary(u) if matches!(u.op, syn::UnOp::Neg(_)) => lit_int(&u.expr).map(|v| -v),
            Expr::Paren(p) => lit_int(&p.expr),
            Expr::Cast(c) => lit_int(&c.expr),
            Expr::Group(g) => lit_int(&g.expr),
            _ => None,
        }
    }

    for item in &file.items {
        match item {
            Item::Type(t) => {
                aliases.insert(t.ident.to_string(), t.ty.to_token_stream().to_string());
            }
            Item::Struct(s) => structs.push(s.ident.to_string()),
            Item::Union(u) => structs.push(u.ident.to_string()),
            Item::Const(c) => {
                if let Some(v) = lit_int(&c.expr) {
                    consts.push((c.ident.to_string(), v));
                }
            }
            Item::ForeignMod(fm) => {
                for fi in &fm.items {
                    match fi {
                        ForeignItem::Fn(f) => funcs.push(f.clone()),
                        ForeignItem::Static(s) => statics.push(s.ident.to_string()),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    #[derive(Clone, Debug)]
    enum Kind {
        Ptr(String),
        Int(String),
        Bool,
        Float(String),
        Color,
        FnPtr(String),
        Void,
        Unsupported,
    }

    fn norm(s: &str) -> String {
        s.replace(' ', "")
    }

    fn classify(ty: &str, aliases: &HashMap<String, String>, structs: &[String], depth: u32) -> Kind {
        if depth > 8 {
            return Kind::Unsupported;
        }
        let n = norm(ty);
        if n == "()" {
            return Kind::Void;
        }
        if n.starts_with("*const") || n.starts_with("*mut") {
            return Kind::Ptr(ty.to_string());
        }
        if n.starts_with("::core::option::Option<") || n.starts_with("Option<") || n.starts_with("::std::option::Option<") {
            return Kind::FnPtr(ty.to_string());
        }
        if n == "bool" {
            return Kind::Bool;
        }
        if n == "f32" || n == "f64" {
            return Kind::Float(n);
        }
        const INTS: &[&str] = &[
            "i8", "i16", "i32", "i64", "isize", "u8", "u16", "u32", "u64", "usize",
        ];
        if INTS.contains(&n.as_str()) {
            return Kind::Int(n);
        }
        if n.contains("c_") && (n.starts_with("::std::os::raw::") || n.starts_with("::core::ffi::") || n.starts_with("::std::ffi::")) {
            return Kind::Int(n);
        }
        if n == "lv_color_t" {
            return Kind::Color;
        }
        if let Some(a) = aliases.get(&n) {
            return classify(a, aliases, structs, depth + 1);
        }
        if structs.iter().any(|s| *s == n) {
            return Kind::Unsupported;
        }
        Kind::Unsupported
    }

    const PREFIXES: &[&str] = &[
        "lv_obj_", "lv_label_", "lv_button_", "lv_image_", "lv_imagebutton_", "lv_animimg_", "lv_arc_",
        "lv_bar_", "lv_slider_", "lv_switch_", "lv_checkbox_", "lv_dropdown_", "lv_roller_",
        "lv_textarea_", "lv_spinbox_", "lv_led_", "lv_line_", "lv_chart_", "lv_table_", "lv_tabview_",
        "lv_tileview_", "lv_list_", "lv_keyboard_", "lv_buttonmatrix_", "lv_spinner_", "lv_scale_",
        "lv_calendar_", "lv_msgbox_", "lv_qrcode_", "lv_barcode_", "lv_menu_", "lv_win_",
        "lv_spangroup_", "lv_span_", "lv_canvas_", "lv_style_", "lv_anim_", "lv_subject_",
        "lv_screen_", "lv_display_", "lv_group_", "lv_indev_", "lv_theme_", "lv_palette_", "lv_timer_",
        "lv_tick_", "lv_tiny_ttf_", "lv_event_", "lv_refr_", "lv_color_", "lv_opa_", "lv_arclabel_",
        "lv_draw_buf_", "lv_snapshot_", "lv_font_", "lv_init", "lv_deinit", "lv_text_", "lv_translation_",
        "lv_gridnav_", "lv_lottie_", "lv_observer_", "lv_xml_", "lv_ime_", "lv_fs_",
    ];

    let mut dispatch = String::new();
    let mut fnptrs = String::new();
    writeln!(dispatch, "pub unsafe fn call(name: &str, args: &[DynArg]) -> Result<DynRet, String> {{ match name {{").unwrap();

    let mut count = 0usize;
    for f in &funcs {
        let name = f.sig.ident.to_string();
        if !name.starts_with("lv_") {
            continue;
        }
        writeln!(fnptrs, "        \"{0}\" => Some({0} as *const () as usize),", name).unwrap();
        if !PREFIXES.iter().any(|p| name.starts_with(p)) || f.sig.variadic.is_some() {
            continue;
        }
        let mut kinds = Vec::new();
        let mut ok = true;
        for inp in &f.sig.inputs {
            if let syn::FnArg::Typed(pt) = inp {
                let ts = pt.ty.to_token_stream().to_string();
                let k = classify(&ts, &aliases, &structs, 0);
                if matches!(k, Kind::Unsupported | Kind::Void) {
                    ok = false;
                    break;
                }
                kinds.push(k);
            } else {
                ok = false;
            }
        }
        if !ok {
            continue;
        }
        let ret = match &f.sig.output {
            ReturnType::Default => Kind::Void,
            ReturnType::Type(_, t) => classify(&t.to_token_stream().to_string(), &aliases, &structs, 0),
        };
        let mut body = String::new();
        let mut call_args = Vec::new();
        for (i, k) in kinds.iter().enumerate() {
            let v = format!("a{i}");
            match k {
                Kind::Ptr(t) => writeln!(body, "let {v} = arg_ptr(args, {i})? as {t};").unwrap(),
                Kind::Int(t) => writeln!(body, "let {v} = arg_int(args, {i})? as {t};").unwrap(),
                Kind::Bool => writeln!(body, "let {v} = arg_int(args, {i})? != 0;").unwrap(),
                Kind::Float(t) => writeln!(body, "let {v} = arg_float(args, {i})? as {t};").unwrap(),
                Kind::Color => writeln!(body, "let {v} = arg_color(args, {i})?;").unwrap(),
                Kind::FnPtr(t) => writeln!(body, "let {v}: {t} = std::mem::transmute::<usize, {t}>(arg_ptr(args, {i})?);").unwrap(),
                _ => unreachable!(),
            }
            call_args.push(v);
        }
        let callexpr = format!("{}({})", name, call_args.join(", "));
        match ret {
            Kind::Void => writeln!(body, "{callexpr}; Ok(DynRet::Void)").unwrap(),
            Kind::Ptr(_) => writeln!(body, "let r = {callexpr}; Ok(DynRet::Ptr(r as usize))").unwrap(),
            Kind::Int(_) => writeln!(body, "let r = {callexpr}; Ok(DynRet::Int(r as i64))").unwrap(),
            Kind::Bool => writeln!(body, "let r = {callexpr}; Ok(DynRet::Int(r as i64))").unwrap(),
            _ => writeln!(body, "let _ = {callexpr}; Ok(DynRet::Void)").unwrap(),
        }
        writeln!(dispatch, "\"{name}\" => {{ if args.len() != {n} {{ return Err(format!(\"{name}: expected {n} args, got {{}}\", args.len())); }} {body} }}", n = kinds.len()).unwrap();
        count += 1;
    }
    writeln!(dispatch, "_ => Err(format!(\"unsupported function `{{}}`\", name)) }} }}").unwrap();

    writeln!(dispatch, "pub fn fn_ptr(name: &str) -> Option<usize> {{ match name {{").unwrap();
    dispatch.push_str(&fnptrs);
    writeln!(dispatch, "        _ => None }} }}").unwrap();

    writeln!(dispatch, "pub fn static_ptr(name: &str) -> Option<usize> {{ unsafe {{ match name {{").unwrap();
    for s in &statics {
        if s.starts_with("lv_") {
            writeln!(dispatch, "        \"{0}\" => Some(&raw const {0} as usize),", s).unwrap();
        }
    }
    writeln!(dispatch, "        _ => None }} }} }}").unwrap();

    writeln!(dispatch, "pub fn const_value(name: &str) -> Option<i64> {{ match name {{").unwrap();
    let mut seen = std::collections::HashSet::new();
    for (n, v) in &consts {
        if n.starts_with("LV_") && seen.insert(n.clone()) {
            writeln!(dispatch, "        \"{n}\" => Some({v}i64),").unwrap();
        }
    }
    writeln!(dispatch, "        _ => None }} }}").unwrap();
    writeln!(dispatch, "pub const DISPATCH_COUNT: usize = {count};").unwrap();

    fs::write(out.join("dispatch.rs"), dispatch).unwrap();
}
