//! The trusted installer holds both sealed files open for the session.
//! File seals establish immutability. Authentication is the installer's
//! pinned manifest check before publishing either descriptor.
use super::*;
use rustix::fs::{SealFlags, fcntl_get_seals};
use std::os::unix::fs::MetadataExt;

fn check(file: &fs::File, dev: u64, ino: u64, size: usize) -> Result<(), NativeError> {
    let required = SealFlags::WRITE | SealFlags::SHRINK | SealFlags::GROW | SealFlags::SEAL;
    if !fcntl_get_seals(file).is_ok_and(|flags| flags.contains(required)) {
        return Err(CORRUPT);
    }
    let m = file.metadata().map_err(io_error)?;
    if !m.is_file() || (m.dev(), m.ino(), m.len()) != (dev, ino, size as u64) {
        return Err(CORRUPT);
    }
    Ok(())
}

pub(super) fn open() -> Result<Image, NativeError> {
    // v3 contract and lengths followed by installer pid/fd, both file
    // identities and the session version. Nothing comes from argv or cwd.
    let (image, len) = image()?;
    let mut footer = [0; FOOTER + 8 + 32 + 16];
    let end = len.checked_sub(footer.len()).ok_or(CORRUPT)?;
    image
        .read_exact_at(&mut footer, end as u64)
        .map_err(io_error)?;
    if &footer[80..] != b"ANVL.session.v1!" {
        return Err(CORRUPT);
    }
    check(&image, get64(&footer, 48)?, get64(&footer, 56)?, len)?;
    let n = get32(&footer, 32)? as usize;
    let size = get32(&footer, 36)? as usize;
    if !(4..=MAX_PAYLOAD).contains(&n) || n >= end || !(4..=MAX_IMAGE).contains(&size) {
        return Err(CORRUPT);
    }
    let pid = get32(&footer, 40)?;
    let fd = get32(&footer, 44)?;
    let worker = OpenOptions::new()
        .read(true)
        .custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32)
        .open(format!("/proc/{pid}/fd/{fd}"))
        .map_err(io_error)?;
    check(&worker, get64(&footer, 64)?, get64(&footer, 72)?, size)?;
    let mut payload = vec![0; n];
    image
        .read_exact_at(&mut payload, (end - n) as u64)
        .map_err(io_error)?;
    Ok(Image::Session {
        payload,
        worker,
        contract: footer[..32].try_into().map_err(|_| CORRUPT)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustix::fs::{MemfdFlags, fcntl_add_seals, memfd_create};

    #[test]
    fn partial_seals_and_replaced_workers_are_rejected() {
        let file = fs::File::from(memfd_create("worker", MemfdFlags::ALLOW_SEALING).unwrap());
        let m = file.metadata().unwrap();
        for seal in [
            SealFlags::SHRINK,
            SealFlags::GROW,
            SealFlags::WRITE,
            SealFlags::SEAL,
        ] {
            assert_eq!(check(&file, m.dev(), m.ino(), 0), Err(CORRUPT));
            fcntl_add_seals(&file, seal).unwrap();
        }
        check(&file, m.dev(), m.ino(), 0).unwrap();
        assert_eq!(check(&file, m.dev(), m.ino() ^ 1, 0), Err(CORRUPT));
        assert_eq!(check(&file, m.dev() ^ 1, m.ino(), 0), Err(CORRUPT));
        assert_eq!(check(&file, m.dev(), m.ino(), 1), Err(CORRUPT));
        assert!(file.write_at(b"x", 0).is_err());
    }
}
