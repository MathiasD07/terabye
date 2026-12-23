//! Reads a whole folder in one macOS call (`getattrlistbulk`): names, sizes, dates and APFS clone sharing.
#![allow(unsafe_code)]

use std::ffi::{CString, OsStr, OsString};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

const RETURNED: u32 = 0x8000_0000;
const NAME: u32 = 0x1;
const DEVICE: u32 = 0x2;
const TYPE: u32 = 0x8;
const MODIFIED: u32 = 0x400;
const INODE: u32 = 0x0200_0000;
const ERROR: u32 = 0x2000_0000;
const MOUNT: u32 = 0x4;
const LINKS: u32 = 0x1;
const ALLOCATED: u32 = 0x4;
const PRIVATE: u32 = 0x8;
const CLONE_ID: u32 = 0x100;
const CLONE_COUNT: u32 = 0x1000;
/// Allows the extended attributes (PRIVATE, CLONE_ID, CLONE_COUNT).
const EXTENDED: u64 = 0x20;

#[repr(C)]
struct Wanted {
    count: u16,
    reserved: u16,
    common: u32,
    volume: u32,
    dir: u32,
    file: u32,
    fork: u32,
}

unsafe extern "C" {
    fn getattrlistbulk(
        dir: i32,
        wanted: *const Wanted,
        buffer: *mut u8,
        size: usize,
        options: u64,
    ) -> i32;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    File,
    Folder,
    Link,
    Other,
}

/// Files that share the same blocks have the same `id`; `count` is how many there are on the whole disk.
#[derive(Clone, Copy, Debug)]
pub struct Shared {
    pub id: u64,
    pub count: u32,
    /// What this file alone takes up.
    pub private: u64,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: OsString,
    pub shape: Shape,
    /// Another disk, or a virtual folder like OrbStack's, is mounted here.
    pub mounted: bool,
    pub device: i32,
    pub inode: u64,
    /// Last change, in seconds since 1970.
    pub modified: i64,
    pub links: u32,
    pub allocated: u64,
    pub shared: Option<Shared>,
}

/// Closes the folder no matter what.
struct Handle(i32);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the descriptor comes from `open` and is only closed here.
        unsafe { libc::close(self.0) };
    }
}

fn open(path: &Path) -> io::Result<Handle> {
    let path = CString::new(path.as_os_str().as_bytes())?;
    // SAFETY: `path` is a valid C string that outlives the call.
    let fd = unsafe {
        libc::open(
            path.as_ptr(),
            libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(Handle(fd))
    }
}

/// Moves through a macOS answer, never reading past the record.
struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Cursor<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let slice = self.bytes.get(self.at..self.at + N)?;
        self.at += N;
        slice.try_into().ok()
    }

    fn u32(&mut self) -> Option<u32> {
        self.take().map(u32::from_ne_bytes)
    }

    fn u64(&mut self) -> Option<u64> {
        self.take().map(u64::from_ne_bytes)
    }
}

/// A record: the fields come in the order of the constants, only those macOS could fill.
fn parse(record: &[u8]) -> Option<Entry> {
    let mut cursor = Cursor {
        bytes: record,
        at: 4,
    };
    let (common, _, dir, file, fork) = (
        cursor.u32()?,
        cursor.u32()?,
        cursor.u32()?,
        cursor.u32()?,
        cursor.u32()?,
    );
    if common & ERROR != 0 && cursor.u32()? != 0 {
        return None;
    }
    let mut entry = Entry {
        name: OsString::new(),
        shape: Shape::Other,
        mounted: false,
        device: 0,
        inode: 0,
        modified: 0,
        links: 1,
        allocated: 0,
        shared: None,
    };
    if common & NAME != 0 {
        let start = cursor.at;
        let offset = i32::from_ne_bytes(cursor.take()?);
        let length = cursor.u32()? as usize;
        let from = start.checked_add_signed(offset as isize)?;
        // The last byte is C's final zero.
        let name = record.get(from..from + length.checked_sub(1)?)?;
        entry.name = OsStr::from_bytes(name).to_os_string();
    }
    if common & DEVICE != 0 {
        entry.device = i32::from_ne_bytes(cursor.take()?);
    }
    if common & TYPE != 0 {
        entry.shape = match cursor.u32()? {
            1 => Shape::File,
            2 => Shape::Folder,
            5 => Shape::Link,
            _ => Shape::Other,
        };
    }
    if common & MODIFIED != 0 {
        entry.modified = i64::from_ne_bytes(cursor.take()?);
        cursor.take::<8>()?;
    }
    if common & INODE != 0 {
        entry.inode = cursor.u64()?;
    }
    if dir & MOUNT != 0 {
        entry.mounted = cursor.u32()? != 0;
    }
    if file & LINKS != 0 {
        entry.links = cursor.u32()?;
    }
    if file & ALLOCATED != 0 {
        entry.allocated = cursor.u64()?;
    }
    let private = if fork & PRIVATE != 0 {
        cursor.u64()?
    } else {
        entry.allocated
    };
    let id = if fork & CLONE_ID != 0 {
        cursor.u64()?
    } else {
        0
    };
    let count = if fork & CLONE_COUNT != 0 {
        cursor.u32()?
    } else {
        1
    };
    if count > 1 && id != 0 {
        entry.shared = Some(Shared { id, count, private });
    }
    Some(entry)
}

/// Everything in a folder, without following symbolic links.
pub fn read(path: &Path) -> io::Result<Vec<Entry>> {
    let folder = open(path)?;
    let wanted = Wanted {
        count: 5,
        reserved: 0,
        common: RETURNED | ERROR | NAME | DEVICE | TYPE | MODIFIED | INODE,
        volume: 0,
        dir: MOUNT,
        file: LINKS | ALLOCATED,
        fork: PRIVATE | CLONE_ID | CLONE_COUNT,
    };
    let mut buffer = vec![0_u8; 128 * 1024];
    let mut entries = Vec::new();
    loop {
        // SAFETY: the descriptor is open, and `buffer` really has the size given.
        let found = unsafe {
            getattrlistbulk(
                folder.0,
                &raw const wanted,
                buffer.as_mut_ptr(),
                buffer.len(),
                EXTENDED,
            )
        };
        if found < 0 {
            return Err(io::Error::last_os_error());
        }
        if found == 0 {
            return Ok(entries);
        }
        let mut at = 0;
        for _ in 0..found {
            let Some(length) = buffer
                .get(at..at + 4)
                .and_then(|bytes| bytes.try_into().ok())
                .map(u32::from_ne_bytes)
            else {
                break;
            };
            let Some(record) = buffer.get(at..at + length as usize) else {
                break;
            };
            entries.extend(parse(record));
            at += length as usize;
        }
    }
}
