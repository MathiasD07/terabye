//! Questions asked directly to macOS: disk space and running programs.
#![allow(unsafe_code)]

use std::ffi::CString;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::model::Disk;

/// The space on the disk that holds `path`.
pub fn disk(path: &Path) -> Option<Disk> {
    let path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut answer = MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: `path` is a valid C string and `answer` has the expected size.
    let failed = unsafe { libc::statfs(path.as_ptr(), answer.as_mut_ptr()) } != 0;
    if failed {
        return None;
    }
    // SAFETY: the call succeeded, macOS filled `answer`.
    let answer = unsafe { answer.assume_init() };
    let block = u64::from(answer.f_bsize);
    Some(Disk {
        total: answer.f_blocks * block,
        free: answer.f_bavail * block,
    })
}

/// The file run by each program, where `ps` sometimes gives only a name.
pub fn programs() -> Vec<String> {
    let mut pids = vec![0_i32; 8192];
    let size = i32::try_from(pids.len() * size_of::<i32>()).unwrap_or(0);
    // SAFETY: `pids` really has the size given.
    let count = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), size) };
    pids.truncate(usize::try_from(count).unwrap_or(0));
    pids.into_iter().filter_map(program).collect()
}

fn program(pid: i32) -> Option<String> {
    let mut path = vec![0_u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: `path` really has the size given.
    let length = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), path.len() as u32) };
    path.truncate(usize::try_from(length).ok().filter(|length| *length > 0)?);
    Some(String::from_utf8_lossy(&path).into_owned())
}
