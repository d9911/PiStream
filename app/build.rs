use std::{env, error::Error, fs, path::PathBuf, process::Command};
fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=assets/icons/pistream.ico");
    println!("cargo:rerun-if-changed=assets/windows/pistream.rc");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    let gnu = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu");
    // tools/builder/cross.py compiles for every processor with Zig.
    println!("cargo:rerun-if-env-changed=PISTREAM_ZIG");
    let zig = env::var("PISTREAM_ZIG").ok();
    let gnu = gnu && zig.is_none();
    let tool = match (gnu, env::var("HOST")?.contains("windows")) {
        _ if zig.is_some() => zig.as_deref().unwrap_or_default(),
        (true, true) => "windres",
        (true, false) => "x86_64-w64-mingw32-windres",
        (false, true) => "rc.exe",
        (false, false) => {
            println!("cargo:warning=The icon is embedded only on Windows or with MinGW.");
            return Ok(());
        }
    };
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("Missing project path")?);
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("Missing output directory")?);
    fs::copy(
        root.join("assets/icons/pistream.ico"),
        out.join("pistream.ico"),
    )?;
    let output = if gnu {
        "pistream-resource.o"
    } else {
        "pistream.res"
    };
    let mut command = Command::new(tool);
    command.current_dir(&out);
    if gnu {
        command
            .arg(root.join("assets/windows/pistream.rc"))
            .args(["-O", "coff", "-o", output]);
    } else if zig.is_some() {
        command
            .args(["rc", "--"])
            .arg(root.join("assets/windows/pistream.rc"))
            .arg(output);
    } else {
        command
            .args(["/nologo", "/fo", output])
            .arg(root.join("assets/windows/pistream.rc"));
    }
    if !command.status()?.success() {
        return Err("Windows icon resource compilation failed".into());
    }
    println!(
        "cargo:rustc-link-arg-bin=PiStreamTerminal={}",
        out.join(output).display()
    );
    Ok(())
}
