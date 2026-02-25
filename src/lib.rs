#[unsafe(no_mangle)]
pub extern "C" fn entrypoint(_input: *mut u8) -> u64 {
    // Non-zero return value indicates failure for SVM
    1
}
