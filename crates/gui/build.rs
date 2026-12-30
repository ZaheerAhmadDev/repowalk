// Use the target resource compiler so Explorer can show the mark before launch.
use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/repowalk.ico");
    println!("cargo:rerun-if-changed=assets/repowalk.rc");
    println!("cargo:rerun-if-env-changed=RC");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let resource = out.join(if msvc { "icon.res" } else { "icon.o" });
    let compiler = env::var_os("RC").map(PathBuf::from).unwrap_or_else(|| {
        if msvc {
            windows_sdk_rc().unwrap_or_else(|| "rc.exe".into())
        } else {
            "windres".into()
        }
    });
    let mut cmd = Command::new(&compiler);
    if msvc {
        cmd.args(["/nologo", "/fo"])
            .arg(&resource)
            .arg("assets/repowalk.rc");
    } else {
        cmd.args(["-i", "assets/repowalk.rc", "-O", "coff", "-o"])
            .arg(&resource);
    }
    assert!(cmd.status().is_ok_and(|s|s.success()),"Could not compile the RepoWalk icon with {compiler:?}. Set RC to the target resource compiler.");
    println!(
        "cargo:rustc-link-arg-bin=repowalk-gui={}",
        resource.display()
    );
}

// Cargo can find MSVC even when the Windows SDK tools are absent from PATH.
fn windows_sdk_rc() -> Option<PathBuf> {
    let bin = PathBuf::from(env::var_os("ProgramFiles(x86)")?).join("Windows Kits/10/bin");
    let arch = if env::consts::ARCH == "aarch64" {
        "arm64"
    } else {
        "x64"
    };
    bin.read_dir()
        .ok()?
        .flatten()
        .map(|entry| entry.path().join(arch).join("rc.exe"))
        .filter(|path| path.is_file())
        .max()
}
