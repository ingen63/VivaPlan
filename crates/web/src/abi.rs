//! Functions of the module for the page. Tested by `make wasm` (`crates/engine/tests/wasm/main.rs`).

#[link(wasm_import_module = "host")]
unsafe extern "C" {
    /// Text of a panic (UTF-8 at `text`, `len` bytes).
    fn log(text: *const u8, len: usize);
}

/// Memory of `len` bytes for a request.
#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0_u8; len].into_boxed_slice()).cast()
}

/// Frees a block of `len` bytes.
///
/// # Safety
/// `block` comes from [`alloc`] with the same `len`, or from [`call`] with the length of the answer plus 4.
#[no_mangle]
pub unsafe extern "C" fn release(block: *mut u8, len: usize) {
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(block, len)));
}

/// Answers the request of `len` bytes at `request`.
///
/// # Safety
/// `request` points to `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn call(request: *const u8, len: usize) -> *mut u8 {
    std::panic::set_hook(Box::new(|info| {
        let text = info.to_string();
        unsafe { log(text.as_ptr(), text.len()) }
    }));
    let answer = super::answer(std::slice::from_raw_parts(request, len));
    let mut block = (answer.len() as u32).to_le_bytes().to_vec();
    block.extend(answer);
    Box::into_raw(block.into_boxed_slice()).cast()
}
