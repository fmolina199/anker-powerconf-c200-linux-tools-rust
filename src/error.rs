use std::ffi::CStr;
use std::fmt;

pub type Result<T> = std::result::Result<T, C200Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum C200Error {
    Errno(i32),
}

impl C200Error {
    pub fn new(errno: i32) -> Self {
        C200Error::Errno(errno)
    }

    pub fn errno(&self) -> i32 {
        match self {
            C200Error::Errno(errno) => *errno,
        }
    }
}

impl fmt::Display for C200Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", strerror(self.errno()))
    }
}

pub fn strerror(errno: i32) -> String {
    let ptr = unsafe { libc::strerror(errno) };
    if ptr.is_null() {
        return format!("error {errno}");
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

pub fn last_errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}
