//! Raw LVGL bindings plus a name-based dynamic call interface.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code, unused_imports)]
#![allow(clippy::all)]
#![allow(unused_unsafe)]
#![allow(unsafe_op_in_unsafe_fn)]
#![allow(unnecessary_transmutes)]

mod bindings {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}
pub use bindings::*;

/// A dynamically typed argument for [`call`].
#[derive(Clone, Copy, Debug)]
pub enum DynArg {
    Ptr(usize),
    Int(i64),
    Float(f64),
    /// 0xRRGGBB
    Color(u32),
}

/// A dynamically typed return value from [`call`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DynRet {
    Void,
    Ptr(usize),
    Int(i64),
}

fn arg_ptr(args: &[DynArg], i: usize) -> Result<usize, String> {
    match args.get(i) {
        Some(DynArg::Ptr(p)) => Ok(*p),
        Some(DynArg::Int(0)) => Ok(0),
        other => Err(format!("argument {i}: expected pointer, got {other:?}")),
    }
}
fn arg_int(args: &[DynArg], i: usize) -> Result<i64, String> {
    match args.get(i) {
        Some(DynArg::Int(v)) => Ok(*v),
        Some(DynArg::Float(v)) => Ok(*v as i64),
        Some(DynArg::Ptr(p)) => Ok(*p as i64),
        Some(DynArg::Color(c)) => Ok(*c as i64),
        None => Err(format!("argument {i} missing")),
    }
}
fn arg_float(args: &[DynArg], i: usize) -> Result<f64, String> {
    match args.get(i) {
        Some(DynArg::Float(v)) => Ok(*v),
        Some(DynArg::Int(v)) => Ok(*v as f64),
        other => Err(format!("argument {i}: expected float, got {other:?}")),
    }
}
fn arg_color(args: &[DynArg], i: usize) -> Result<lv_color_t, String> {
    let c = match args.get(i) {
        Some(DynArg::Color(c)) => *c,
        Some(DynArg::Int(v)) => *v as u32,
        other => return Err(format!("argument {i}: expected color, got {other:?}")),
    };
    Ok(lv_color_t { red: (c >> 16) as u8, green: (c >> 8) as u8, blue: c as u8 })
}

include!(concat!(env!("OUT_DIR"), "/dispatch.rs"));
