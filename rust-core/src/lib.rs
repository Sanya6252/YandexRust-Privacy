use std::ffi::{CStr, CString};
use std::os::raw::c_char;

#[no_mangle]
pub unsafe extern "C" fn yarust_normalize_address(input: *const c_char) -> *mut c_char {
    if input.is_null() { return std::ptr::null_mut(); }
    let raw = match CStr::from_ptr(input).to_str() {
        Ok(v) => v.trim(),
        Err(_) => return std::ptr::null_mut(),
    };
    if raw.is_empty() { return CString::new("").unwrap().into_raw(); }
    let result = if raw.contains(' ') || (!raw.contains('.') && !raw.starts_with("localhost")) {
        format!("https://yandex.ru/search/?text={}", raw.replace(' ', "+"))
    } else if raw.starts_with("http://") || raw.starts_with("https://") {
        raw.to_owned()
    } else {
        format!("https://{raw}")
    };
    CString::new(result.replace('\0', "")).unwrap().into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn yarust_free_string(value: *mut c_char) {
    if !value.is_null() { drop(CString::from_raw(value)); }
}
