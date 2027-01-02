use super::HexPtr;

/// Assumed to be unique, so it should not be copied.
#[derive(Default)]
#[repr(C)]
pub struct FfiString {
    /// May be null.
    ptr: *mut u8,
    len: usize,
    cap: usize,
}

impl FfiString {
    // SAFETY: `self.ptr` must point to an allocation of at least length `self.len`.
    pub unsafe fn to_str(&self) -> &str {
        unsafe {
            if self.ptr.is_null() {
                return "";
            }
            let bytes = std::slice::from_raw_parts(self.ptr, self.len);
            // Unwrap because Inne strings should be UTF-8.
            str::from_utf8(bytes).unwrap()
        }
    }
}

impl From<String> for FfiString {
    fn from(value: String) -> Self {
        let cap = value.capacity();
        let str = value.leak();
        Self {
            ptr: str.as_mut_ptr(),
            len: str.len(),
            cap,
        }
    }
}

impl std::fmt::Debug for FfiString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FfiString")
            .field("ptr", &HexPtr(self.ptr))
            .field("len", &self.len)
            .field("cap", &self.cap)
            .finish()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ffi_string_new() -> FfiString {
    String::new().into()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ffi_string_get_byte(ffi_string: FfiString, index: usize) -> u8 {
    assert!(index < ffi_string.len);
    unsafe { *ffi_string.ptr.add(index) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ffi_string_push_char(ffi_string: FfiString, char_u32: u32) -> FfiString {
    unsafe {
        let mut string = String::from_raw_parts(ffi_string.ptr, ffi_string.len, ffi_string.cap);
        string.push(char_u32.try_into().unwrap());
        return FfiString::from(string);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ffi_string_finish(ffi_string: FfiString) -> FfiString {
    ffi_string.into()
}

/// The caller must ensure that the given string references uniquely-owned
/// valid memory allocated by the global allocator.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ffi_string_drop(ffi_string: FfiString) {
    unsafe {
        let _ = String::from_raw_parts(ffi_string.ptr, ffi_string.len, ffi_string.cap);
    }
}
