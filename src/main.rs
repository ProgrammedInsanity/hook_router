use console::strip_ansi_codes;
use std::{
    env, fs,
    io::{self, Read, Write},
    os::unix::fs::PermissionsExt,
    process::{Command, Stdio, exit},
};

fn is_executable(md: &fs::Metadata) -> bool {
    md.is_file() && (md.permissions().mode() & 0o111 != 0)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let mut input_buffer = vec![];
    io::stdin().read_to_end(&mut input_buffer).unwrap();

    let object: String = args[0].clone();
    let operation: String = args[1].clone();
    let sub_operation: String = args[2].clone();

    let mut path_dir = env::current_exe().unwrap();
    path_dir.pop();

    let path_dir = path_dir
        .join("qemu.d")
        .join(object)
        .join(operation)
        .join(sub_operation);

    if !path_dir.is_dir() {
        return;
    }

    for entry in fs::read_dir(path_dir).unwrap() {
        if let Ok(entry) = entry
            && let Ok(metadata) = entry.metadata()
            && is_executable(&metadata)
        {
            eprintln!("EXECUTING {}", entry.path().display());

            let child = Command::new(entry.path())
                .env("LC_ALL", "C")
                .env("PATH", "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin")
                .args(&args)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap_or_else(|error| {
                    panic!(
                        "Failed to spawn child process for {} with error: {}",
                        entry.path().display(),
                        error
                    )
                });

            {
                child
                    .stdin
                    .as_ref()
                    .unwrap()
                    .write_all(&input_buffer)
                    .expect("Failed to write to stdin of child process");
            };

            let output = child.wait_with_output().unwrap();

            // The error box of virtual machine manager doesn't display them properly so let's just remove them.
            let stderr_child =
                strip_ansi_codes(&String::from_utf8_lossy(&output.stderr)).to_string();

            if let Some(status_code) = output.status.code()
                && status_code != 0
            {
                eprintln!("\n-----ERROR PROGRAM-----");
                eprintln!("----- {} -----", entry.path().display());
                eprintln!("\n{stderr_child}");
                eprintln!("\n----- END STDERR OF PROGRAM -----");
                exit(status_code);
            }
        }
    }
}
