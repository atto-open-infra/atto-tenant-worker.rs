//! Linux host launcher for an independently qualified immutable worker.
use sha2::{Digest, Sha256};
use std::{
    io,
    os::unix::process::CommandExt,
    path::Path,
    process::{Child, Command, Stdio},
};
pub fn launch(path: &Path, digest: [u8; 32], qualified: bool) -> io::Result<Child> {
    if !qualified || !path.is_absolute() {
        return Err(io::Error::other("unqualified placement"));
    }
    let mut file = std::fs::File::open(path)?;
    let mut hash = Sha256::new();
    io::copy(&mut file, &mut hash)?;
    if <[u8; 32]>::from(hash.finalize()) != digest {
        return Err(io::Error::other("image mismatch"));
    }
    use std::os::fd::AsRawFd;
    let mut cmd = Command::new(format!("/proc/self/fd/{}", file.as_raw_fd()));
    cmd.env_clear()
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // SAFETY: only Linux syscalls in the pre-exec child. Keep the image
    // descriptor available until exec, and mark inherited descriptors CLOEXEC.
    unsafe {
        cmd.pre_exec(|| {
            if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0
                || libc::syscall(libc::SYS_close_range, 3u32, u32::MAX, 4u32) != 0
            {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    cmd.spawn()
}
#[test]
fn qualified_fixture() {
    let path = Path::new("/bin/true");
    let digest = Sha256::digest(std::fs::read(path).unwrap()).into();
    let mut child = launch(path, digest, true).unwrap();
    assert!(child.wait().unwrap().success())
}
