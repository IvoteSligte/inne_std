use crate::ffi::*;

pub type FfiFile = FfiArc<std::fs::File>;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_read_to_string(path: FfiString) -> FfiResult<FfiString> {
    unsafe { FfiResult::from_io(std::fs::read_to_string(path.to_str()).map(FfiString::from)) }
}

/// Writes a string as the entire content of a file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_write_entire_content(
    path: FfiString,
    text: FfiString,
) -> FfiResult<()> {
    unsafe { FfiResult::from_io(std::fs::write(path.to_str(), text.to_str())) }
}

/// Opens a file and returns a pointer to it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_open(path: FfiString) -> FfiResult<FfiFile> {
    unsafe { FfiResult::from_io(std::fs::File::open(path.to_str()).map(FfiFile::new)) }
}

/// Closes and frees a file.
#[unsafe(no_mangle)]
pub extern "C" fn file_close(_file: FfiFile) {}
