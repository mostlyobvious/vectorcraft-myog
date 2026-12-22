use crate::{MANIFEST, run};
use serde_json::json;

#[used]
#[unsafe(link_section = "vc_manifest")]
static MANIFEST_SECTION: [u8; MANIFEST.len()] = *MANIFEST.as_bytes().first_chunk().unwrap();

#[unsafe(no_mangle)]
pub extern "C" fn vc_alloc(size: u32) -> *mut u8 {
    Vec::leak(vec![0; size as usize]).as_mut_ptr()
}

/// # Safety
/// The host passes two blocks from `vc_alloc`, filled to the given lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vc_run(
    input: *const u8,
    input_len: u32,
    params: *const u8,
    params_len: u32,
) -> i64 {
    let (input, params) = unsafe {
        (
            std::slice::from_raw_parts(input, input_len as usize),
            std::slice::from_raw_parts(params, params_len as usize),
        )
    };
    let (Ok(input), Ok(params)) = (
        serde_json::from_slice(input),
        serde_json::from_slice(params),
    ) else {
        return -1;
    };
    let output = match run(&input, &params) {
        Ok(result) => result,
        Err(message) => json!({"error": message}),
    };
    let bytes = output.to_string().into_bytes().leak();
    ((bytes.len() as i64) << 32) | bytes.as_ptr() as i64
}
