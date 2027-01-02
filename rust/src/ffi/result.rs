use super::FfiString;

/// If `error.ptr` is `null`, then `data` must be non-null.
#[derive(Debug)]
#[repr(C)]
pub struct FfiResult<T> {
    error: FfiString,
    data: T,
}

impl<T> FfiResult<T> {
    pub fn ok(data: T) -> Self {
        FfiResult {
            data,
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

    pub fn from_io(result: std::io::Result<T>) -> Self {
        match result {
            Ok(ok) => Self::ok(ok),
            Err(err) => Self::err(err),
        }
    }
}
