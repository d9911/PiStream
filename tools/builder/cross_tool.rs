//! Tools for another system, all in one program. It is copied under names like
//! `aarch64-apple-darwin-gcc`: configure scripts look for exactly such names and need no settings.
//! C is compiled by Zig, started through cargo-zigbuild, which translates the options.
//! `macos-ld` hands the arguments of rustc to the linker that comes with Rust.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

fn variable(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{name} is set by tools/builder/cross.py"))
}

/// The name of the system for Zig.
fn zig_target(name: &str) -> &'static str {
    match name {
        "x86_64-unknown-linux-gnu" => "x86_64-linux-gnu.2.35",
        "aarch64-unknown-linux-gnu" => "aarch64-linux-gnu.2.35",
        "x86_64-apple-darwin" => "x86_64-macos.11.0",
        "aarch64-apple-darwin" => "aarch64-macos.11.0",
        "x86_64-w64-mingw32" => "x86_64-windows-gnu",
        "i686-w64-mingw32" => "x86-windows-gnu",
        "aarch64-w64-mingw32" => "aarch64-windows-gnu",
        _ => panic!("Unknown system: {name}"),
    }
}

/// One argument per line. A backslash protects a space, a quote or another backslash.
fn read_list(text: &str) -> Vec<String> {
    let argument = |line: &str| {
        let inner = line.strip_prefix('"').and_then(|l| l.strip_suffix('"'));
        let mut result = String::new();
        let mut letters = inner.unwrap_or(line).chars().peekable();
        while let Some(letter) = letters.next() {
            match letters.peek() {
                Some(&next) if letter == '\\' && matches!(next, '\\' | ' ' | '"') => {
                    result.push(next);
                    letters.next();
                }
                _ => result.push(letter),
            }
        }
        result
    };
    text.lines().filter(|line| !line.is_empty()).map(argument).collect()
}

/// The linker reads its list by the rules of Unix and would drop the backslashes of Windows paths.
fn write_list(arguments: &[String], windows: bool) -> String {
    let line = |argument: &String| {
        let argument = if windows {
            argument.replace('\\', "/")
        } else {
            argument.replace('\\', "\\\\")
        };
        format!("\"{}\"\n", argument.replace('"', "\\\""))
    };
    arguments.iter().map(line).collect()
}

fn link_for_macos() -> Command {
    let mut arguments = Vec::new();
    let mut folder = env::temp_dir();
    for argument in env::args().skip(1) {
        if let Some(file) = argument.strip_prefix('@') {
            arguments.extend(read_list(&fs::read_to_string(file).expect("list of arguments")));
            folder = PathBuf::from(file).parent().map(PathBuf::from).unwrap_or(folder);
        } else {
            arguments.push(argument);
        }
    }
    // The flavor selects the linker and has to stay on the command line.
    if arguments.first().is_some_and(|first| first == "-flavor") {
        arguments.drain(..2);
    }
    let list = folder.join(format!("macos-ld-{}", std::process::id()));
    fs::write(&list, write_list(&arguments, cfg!(windows))).expect("list of arguments");
    let mut command = Command::new(variable("PISTREAM_LLD"));
    command.args(["-flavor", "darwin"]).arg(format!("@{}", list.display()));
    command
}

fn main() -> ExitCode {
    let own = env::args().next().expect("own name");
    let own = Path::new(&own).file_name().expect("file name").to_string_lossy();
    let (system, tool) = own.trim_end_matches(".exe").rsplit_once('-').expect("SYSTEM-gcc");
    let mut command = match tool {
        "ld" => link_for_macos(),
        "nm" => Command::new(variable("PISTREAM_NM")),
        _ => Command::new(variable("PISTREAM_ZIGBUILD")),
    };
    match tool {
        "ld" => {}
        "nm" => {
            command.args(env::args().skip(1));
        }
        "gcc" => {
            // Zig checks for undefined behaviour by default; hand-tuned C does not expect that.
            command
                .args(["zig", "cc", "--", "-target", zig_target(system), "-g0"])
                .arg("-fno-sanitize=undefined")
                .args(env::args().skip(1));
        }
        _ => {
            command.args(["zig", tool, "--"]).args(env::args().skip(1));
        }
    }
    // MSYS2 can pass on a temporary folder that does not exist, and Zig needs one for macOS.
    let folder = variable("PISTREAM_TEMP");
    for name in ["TMP", "TEMP", "TMPDIR"] {
        command.env(name, &folder);
    }
    let status = command.status().unwrap_or_else(|error| panic!("{command:?}: {error}"));
    status.code().map_or(ExitCode::FAILURE, |code| ExitCode::from(code as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_paths_survive_both_ways_of_writing_them() {
        let expected = "\"F:/data/my files/a.o\"\n\"-dead_strip\"\n";
        for text in [
            "F:\\\\data\\\\my\\ files\\\\a.o\n-dead_strip\n",
            "\"F:\\data\\my files\\a.o\"\r\n-dead_strip\r\n",
        ] {
            assert_eq!(write_list(&read_list(text), true), expected, "{text}");
        }
        assert_eq!(write_list(&read_list("/tmp/my\\ files/a.o\n"), false), "\"/tmp/my files/a.o\"\n");
    }
}
