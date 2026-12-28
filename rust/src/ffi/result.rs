use super::FfiString;

/// If `error.ptr` is `null`, then `data` must be non-null.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct FfiResult<T> {
    error: FfiString,
    data: std::mem::ManuallyDrop<T>,
}

impl<T> FfiResult<T> {
    /// SAFETY: `data` will not be dropped, so it should not implement [Drop].
    pub unsafe fn ok(data: T) -> Self {
        FfiResult {
            data: std::mem::ManuallyDrop::new(data),
            error: FfiString::default(),
        }
    }

    pub fn err(message: impl ToString) -> Self {
        FfiResult {
            // SAFETY: `data` is never read.
            data: unsafe { std::mem::zeroed() },
            error: FfiString::from(message.to_string()),
        }
    }

    /// SAFETY: `data` will not be dropped, so it should not implement [Drop].
    pub unsafe fn from_io(result: std::io::Result<T>) -> Self {
        match result {
            // SAFETY: caller manages safety.
            Ok(ok) => unsafe { Self::ok(ok) },
            Err(err) => Self::err(err),
        }
    }
}
