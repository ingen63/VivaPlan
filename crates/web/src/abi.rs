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
/// `block` comes from [`alloc`] with the same `len`, or from [`call`], [`part`] or [`merge`] with the length of the answer plus 4.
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
    report_panics();
    block(&super::answer(std::slice::from_raw_parts(request, len)))
}

/// #497: Computes part `index` of `count` of the request (see [`super::part`]).
///
/// # Safety
/// As for [`call`].
#[no_mangle]
pub unsafe extern "C" fn part(request: *const u8, len: usize, index: usize, count: usize) -> *mut u8 {
    report_panics();
    block(&super::part(std::slice::from_raw_parts(request, len), index, count))
}

/// #497: Answers the request from its parts. `parts` holds `count` pairs of a pointer and a length.
///
/// # Safety
/// As for [`call`]; every pair points to readable bytes.
#[no_mangle]
pub unsafe extern "C" fn merge(request: *const u8, len: usize, parts: *const [usize; 2], count: usize) -> *mut u8 {
    report_panics();
    let parts: Vec<&[u8]> = (0..count)
        .map(|i| {
            let [at, len] = parts.add(i).read_unaligned();
            std::slice::from_raw_parts(at as *const u8, len)
        })
        .collect();
    block(&super::merge(std::slice::from_raw_parts(request, len), &parts))
}

fn report_panics() {
    std::panic::set_hook(Box::new(|info| {
        let text = info.to_string();
        unsafe { log(text.as_ptr(), text.len()) }
    }));
}

/// The answer with its length in front.
fn block(answer: &[u8]) -> *mut u8 {
    let mut block = (answer.len() as u32).to_le_bytes().to_vec();
    block.extend(answer);
    Box::into_raw(block.into_boxed_slice()).cast()
}
