//! File seals establish immutability. Installed sessions use the installer's
//! pinned manifest check. Portable batches still verify their full v3 image.
use super::*;
use rustix::fs::{
    Access, MemfdFlags, SealFlags, access, fcntl_add_seals, fcntl_get_seals, memfd_create,
};
use std::os::unix::fs::MetadataExt;

fn required_seals() -> SealFlags {
    SealFlags::WRITE | SealFlags::SHRINK | SealFlags::GROW | SealFlags::SEAL
}

fn check(file: &fs::File, dev: u64, ino: u64, size: usize) -> Result<(), NativeError> {
    if !fcntl_get_seals(file).is_ok_and(|flags| flags.contains(required_seals())) {
        return Err(CORRUPT);
    }
    let m = file.metadata().map_err(io_error)?;
    if !m.is_file() || (m.dev(), m.ino(), m.len()) != (dev, ino, size as u64) {
        return Err(CORRUPT);
    }
    Ok(())
}

// This is optional staging only. Decide on unsupported hosts before
// processing the first request, and never retry an execution.
pub(super) fn batch_worker(bytes: &[u8]) -> Result<Option<fs::File>, NativeError> {
    let flags = MemfdFlags::ALLOW_SEALING | MemfdFlags::CLOEXEC;
    let Ok(fd) = memfd_create("anvl-batch-worker", flags) else {
        return Ok(None);
    };
    stage_batch(fs::File::from(fd), bytes)
}

fn stage_batch(mut file: fs::File, bytes: &[u8]) -> Result<Option<fs::File>, NativeError> {
    let original = file.metadata().map_err(io_error)?;
    let path = format!("/proc/self/fd/{}", file.as_raw_fd());
    // Respect the host's noexec policy. Only narrow the default permissions.
    if original.mode() & 0o100 == 0
        || file
            .set_permissions(fs::Permissions::from_mode(0o500))
            .is_err()
        || access(path.as_str(), Access::EXEC_OK).is_err()
    {
        return Ok(None);
    }
    file.write_all(bytes).map_err(io_error)?;
    if fcntl_add_seals(&file, required_seals()).is_err() {
        return Ok(None);
    }
    // Keep only a read-only descriptor. Once sealed, identity or byte
    // mismatches are fatal, even on a host supporting ordinary staging.
    let worker = fs::File::open(path).map_err(io_error)?;
    verify_copy(&worker, &original, bytes)?;
    Ok(Some(worker))
}

fn verify_copy(file: &fs::File, original: &fs::Metadata, bytes: &[u8]) -> Result<(), NativeError> {
    check(file, original.dev(), original.ino(), bytes.len())?;
    let mut buf = [0; 64 * 1024];
    for pos in (0..bytes.len()).step_by(buf.len()) {
        let len = buf.len().min(bytes.len() - pos);
        file.read_exact_at(&mut buf[..len], pos as u64)
            .map_err(io_error)?;
        if buf[..len] != bytes[pos..pos + len] {
            return Err(CORRUPT);
        }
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
    Ok(Image::Sealed {
        payload,
        worker,
        contract: footer[..32].try_into().map_err(|_| CORRUPT)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_checks_the_sealed_bytes_including_the_last_partial_chunk() {
        let file = fs::File::from(memfd_create("worker", MemfdFlags::ALLOW_SEALING).unwrap());
        let mut expected = vec![0x7e; 65_537];
        file.write_all_at(&expected, 0).unwrap();
        let m = file.metadata().unwrap();
        assert_eq!(verify_copy(&file, &m, &expected), Err(CORRUPT));
        fcntl_add_seals(
            &file,
            SealFlags::SEAL | SealFlags::WRITE | SealFlags::SHRINK | SealFlags::GROW,
        )
        .unwrap();
        verify_copy(&file, &m, &expected).unwrap();
        assert_eq!(verify_copy(&file, &m, &expected[..65_536]), Err(CORRUPT));
        expected[65_536] ^= 1;
        assert_eq!(verify_copy(&file, &m, &expected), Err(CORRUPT));
    }

    #[test]
    fn batch_does_not_enable_execution_on_a_non_executable_file() {
        let file = fs::File::from(memfd_create("worker", MemfdFlags::ALLOW_SEALING).unwrap());
        file.set_permissions(fs::Permissions::from_mode(0o600))
            .unwrap();
        assert!(stage_batch(file, b"test").unwrap().is_none());
    }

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
