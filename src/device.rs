use std::ffi::CString;
use std::os::unix::io::RawFd;

use crate::error::{last_errno, C200Error, Result};
use crate::ioctl;

pub trait Device {
    fn xu_query(
        &mut self,
        unit: u8,
        selector: u8,
        query: u8,
        size: u16,
        payload: &mut [u8],
    ) -> Result<()>;
    fn v4l2_get(&mut self, id: u32) -> Result<i32>;
    fn v4l2_set(&mut self, id: u32, value: i32) -> Result<()>;
}

pub struct RealDevice {
    fd: RawFd,
}

impl RealDevice {
    pub fn open(path: &str) -> Result<RealDevice> {
        let c_path = CString::new(path).map_err(|_| C200Error::new(libc::EINVAL))?;
        let fd = unsafe { libc::open(c_path.as_ptr(), libc::O_RDWR, 0) };
        if fd < 0 {
            return Err(C200Error::new(last_errno()));
        }
        Ok(RealDevice { fd })
    }
}

impl Drop for RealDevice {
    fn drop(&mut self) {
        unsafe { libc::close(self.fd) };
    }
}

impl Device for RealDevice {
    fn xu_query(
        &mut self,
        unit: u8,
        selector: u8,
        query: u8,
        size: u16,
        payload: &mut [u8],
    ) -> Result<()> {
        let ctrl = ioctl::XuControlQuery {
            unit,
            selector,
            query,
            size,
            data: payload.as_mut_ptr(),
        };

        let rc = unsafe { libc::ioctl(self.fd, ioctl::UVCIOC_CTRL_QUERY as libc::c_ulong, &ctrl) };
        if rc < 0 {
            return Err(C200Error::new(last_errno()));
        }

        Ok(())
    }

    fn v4l2_get(&mut self, id: u32) -> Result<i32> {
        let mut control = ioctl::V4l2Control { id, value: 0 };

        let rc =
            unsafe { libc::ioctl(self.fd, ioctl::VIDIOC_G_CTRL as libc::c_ulong, &mut control) };
        if rc < 0 {
            return Err(C200Error::new(last_errno()));
        }

        Ok(control.value)
    }

    fn v4l2_set(&mut self, id: u32, value: i32) -> Result<()> {
        let mut control = ioctl::V4l2Control { id, value };

        let rc =
            unsafe { libc::ioctl(self.fd, ioctl::VIDIOC_S_CTRL as libc::c_ulong, &mut control) };
        if rc < 0 {
            return Err(C200Error::new(last_errno()));
        }

        Ok(())
    }
}

#[cfg(test)]
pub struct FakeDevice {
    pub lengths: std::collections::HashMap<u8, u16>,
    pub payloads: std::collections::HashMap<u8, Vec<u8>>,
    pub v4l2: std::collections::HashMap<u32, i32>,
    pub queries: Vec<(u8, u8, u8, u16, Vec<u8>)>,
    pub errno: Option<i32>,
}

#[cfg(test)]
impl FakeDevice {
    pub fn new() -> Self {
        FakeDevice {
            lengths: std::collections::HashMap::new(),
            payloads: std::collections::HashMap::new(),
            v4l2: std::collections::HashMap::new(),
            queries: Vec::new(),
            errno: None,
        }
    }

    pub fn control(&mut self, selector: u8, length: u16, payload: &[u8]) {
        self.lengths.insert(selector, length);
        self.payloads.insert(selector, payload.to_vec());
    }
}

#[cfg(test)]
impl Device for FakeDevice {
    fn xu_query(
        &mut self,
        unit: u8,
        selector: u8,
        query: u8,
        size: u16,
        payload: &mut [u8],
    ) -> Result<()> {
        if let Some(errno) = self.errno {
            return Err(C200Error::new(errno));
        }

        match query {
            crate::vendor::GET_LEN => {
                let length = self.lengths.get(&selector).copied().unwrap_or(0);
                payload[..2].copy_from_slice(&length.to_le_bytes());
            }
            crate::vendor::GET_CUR => {
                let stored = self.payloads.get(&selector).cloned().unwrap_or_default();
                let len = (size as usize).min(stored.len());
                payload[..len].copy_from_slice(&stored[..len]);
            }
            crate::vendor::SET_CUR => {
                self.queries.push((
                    unit,
                    selector,
                    query,
                    size,
                    payload[..size as usize].to_vec(),
                ));
            }
            _ => return Err(C200Error::new(libc::EINVAL)),
        }

        Ok(())
    }

    fn v4l2_get(&mut self, id: u32) -> Result<i32> {
        if let Some(errno) = self.errno {
            return Err(C200Error::new(errno));
        }
        self.v4l2
            .get(&id)
            .copied()
            .ok_or(C200Error::new(libc::ENOTTY))
    }

    fn v4l2_set(&mut self, id: u32, value: i32) -> Result<()> {
        if let Some(errno) = self.errno {
            return Err(C200Error::new(errno));
        }
        self.v4l2.insert(id, value);
        Ok(())
    }
}
