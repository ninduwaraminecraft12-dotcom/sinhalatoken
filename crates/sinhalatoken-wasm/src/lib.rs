//! Zero-import WebAssembly bindings (`wasm32-unknown-unknown`) for SinhalaToken.

use std::cell::RefCell;
use std::ptr::NonNull;
use std::slice;

use sinhalatoken_core::json::JsonValue;
use sinhalatoken_core::mcp::handle_mcp_message;
use sinhalatoken_core::{analyze_text, benchmark_json, benchmark_markdown, compare_pair};

thread_local! {
    static RESULT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static ERROR_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn set_result(s: String) {
    RESULT_BUF.with(|b| *b.borrow_mut() = s.into_bytes());
}

fn set_error(msg: impl Into<String>) -> i32 {
    ERROR_BUF.with(|b| *b.borrow_mut() = msg.into().into_bytes());
    -1
}

unsafe fn read_utf8<'a>(ptr: *const u8, len: usize) -> Result<&'a str, i32> {
    let bytes = if len == 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(ptr, len) }
    };
    std::str::from_utf8(bytes).map_err(|e| set_error(format!("Invalid UTF-8: {e}")))
}

#[no_mangle]
pub extern "C" fn st_alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return NonNull::<u8>::dangling().as_ptr();
    }
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// # Safety
/// `ptr` must have been allocated via `st_alloc(len)` and not yet freed.
#[no_mangle]
pub unsafe extern "C" fn st_free(ptr: *mut u8, len: usize) {
    if len == 0 || ptr.is_null() {
        return;
    }
    unsafe {
        drop(Vec::from_raw_parts(ptr, 0, len));
    }
}

#[no_mangle]
pub extern "C" fn st_result_ptr() -> *const u8 {
    RESULT_BUF.with(|b| b.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn st_result_len() -> usize {
    RESULT_BUF.with(|b| b.borrow().len())
}

#[no_mangle]
pub extern "C" fn st_error_ptr() -> *const u8 {
    ERROR_BUF.with(|b| b.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn st_error_len() -> usize {
    ERROR_BUF.with(|b| b.borrow().len())
}

/// # Safety
/// `[ptr, ptr + len)` must be valid UTF-8 bytes in WASM memory.
#[no_mangle]
pub unsafe extern "C" fn st_analyze(ptr: *const u8, len: usize) -> i32 {
    let Ok(text) = (unsafe { read_utf8(ptr, len) }) else {
        return -1;
    };
    set_result(analyze_text(text).to_json().to_json_string());
    0
}

/// # Safety
/// `[ptr, ptr + len)` must be valid UTF-8 JSON bytes in WASM memory.
#[no_mangle]
pub unsafe extern "C" fn st_compare(ptr: *const u8, len: usize) -> i32 {
    let Ok(raw) = (unsafe { read_utf8(ptr, len) }) else {
        return -1;
    };
    let parsed = match JsonValue::parse(raw) {
        Ok(v) => v,
        Err(e) => return set_error(e),
    };
    let si = parsed.get_str("sinhala").unwrap_or("");
    let en = parsed.get_str("english").unwrap_or("");
    let sg = parsed.get_str("singlish");
    set_result(compare_pair(si, en, sg).to_json_string());
    0
}

#[no_mangle]
pub extern "C" fn st_bench_json() -> i32 {
    set_result(benchmark_json().to_json_string());
    0
}

#[no_mangle]
pub extern "C" fn st_bench_markdown() -> i32 {
    set_result(benchmark_markdown());
    0
}

/// # Safety
/// `[ptr, ptr + len)` must be valid UTF-8 JSON-RPC 2.0 bytes in WASM memory.
#[no_mangle]
pub unsafe extern "C" fn st_mcp_handle(ptr: *const u8, len: usize) -> i32 {
    let Ok(raw) = (unsafe { read_utf8(ptr, len) }) else {
        return -1;
    };
    match handle_mcp_message(raw) {
        Some(reply) => {
            set_result(reply);
            1
        }
        None => {
            set_result(String::new());
            0
        }
    }
}
