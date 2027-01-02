pub mod arc;
pub mod result;
pub mod string;

pub use arc::FfiArc;
pub use result::FfiResult;
pub use string::FfiString;

pub fn leak<T>(value: T) -> &'static mut T {
    Box::leak(Box::new(value))
}

/// The given `data` must have come from [Box::leak]
pub unsafe fn drop_leaked<T>(ptr: &mut T) {
    unsafe {
        let _ = Box::from_non_null(ptr.into());
    }
}

/// The given `data` must have come from [Box::leak]
pub unsafe fn drop_leaked_slice<T>(ptr: *mut T, len: usize) {
    unsafe {
        assert!(!ptr.is_null());
        let _ = Box::from_raw(std::slice::from_raw_parts_mut(ptr, len));
    }
}

/// Helper for printing pointers as hex.
struct HexPtr<T>(*const T);

impl<T> std::fmt::Debug for HexPtr<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "0x{:x}", self.0 as usize)
    }
}
