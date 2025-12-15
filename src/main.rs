use console::strip_ansi_codes;
use std::{
    env, fs,
    io::{self, Read, Write},
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Stdio, exit},
};

fn is_executable(md: &fs::Metadata) -> bool {
    md.is_file() && (md.permissions().mode() & 0o111 != 0)
}

fn run_executables_in_dir(path_dir: &Path, args: &[String], input_buffer: &[u8]) {
    if !path_dir.is_dir() {
        return;
    }

    let mut executable_files: Vec<_> = match fs::read_dir(path_dir) {
        Ok(dir) => dir
            .filter_map(|entry| {
                let entry = entry.ok()?;
                let metadata = entry.metadata().ok()?;
                is_executable(&metadata).then(|| entry.path())
            })
            .collect(),
        Err(e) => {
            panic!("Failed to read directory: {e}");
        }
    };

    executable_files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

    for entry_path in executable_files {
        eprintln!("EXECUTING {entry_path:#?}");

        let child = Command::new(&entry_path)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|error| {
                panic!("Failed to spawn child process for {entry_path:#?} with error: {error}",)
            });

        {
            child
                .stdin
                .as_ref()
                .unwrap()
                .write_all(input_buffer)
                .expect("Failed to write to stdin of child process");
        };

        let output = child.wait_with_output().expect("Failed to wait on child");

        // The error box of virtual machine manager doesn't display them properly so let's just remove them.
        let stderr_child = strip_ansi_codes(&String::from_utf8_lossy(&output.stderr)).to_string();

        if let Some(status_code) = output.status.code()
            && status_code != 0
        {
            eprintln!("\n-----ERROR PROGRAM-----");
            eprintln!("----- {entry_path:#?} -----");
            eprintln!("\n{stderr_child}");
            eprintln!("\n----- END STDERR OF PROGRAM -----");
            exit(status_code);
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("{args:#?}");

    let mut input_buffer = vec![];
    io::stdin().read_to_end(&mut input_buffer).unwrap();

    let path_dir = Path::new(&args[0]).with_added_extension("d");

    // args[1] // object
    // args[2] // operation
    // args[3] // sub_operation
    // args[4] // shutoff reason

    let mut all: Vec<[Option<&String>; 4]> = Vec::new();

    for mask in 0..16 {
        let args = [
            if mask & 0b0001 != 0 {
                Some(&args[1])
            } else {
                None
            },
            if mask & 0b0010 != 0 {
                Some(&args[2])
            } else {
                None
            },
            if mask & 0b0100 != 0 {
                Some(&args[3])
            } else {
                None
            },
            if mask & 0b1000 != 0 {
                Some(&args[4])
            } else {
                None
            },
        ];

        all.push(args);
    }

    'argument_combinations_loop: for argument_combinations in all {
        let mut executables_dir = path_dir.clone();

        let trailing_nones = argument_combinations
            .iter()
            .rev()
            .take_while(|x| x.is_none())
            .count();

        for arg in &argument_combinations[..(4 - trailing_nones)] {
            let arg = match arg {
                Some(string) => string,
                None => "*",
            };

            // Before 10.5.0 there was no shutoff reason provided and instead `-` was passed as the fourth argument.
            // Startup hooks obviously also receive a `-`.
            // We need to skip argument_combinations_loop since this case is already covered by
            // - None or Some
            // - None or Some
            // - None or Some
            // - None
            if arg == "-" {
                continue 'argument_combinations_loop;
            }

            executables_dir.push(arg);
        }

        // If we don't do this we will execute hooks that will already be executed by libvirt itself.
        if trailing_nones == 4 {
            executables_dir.push("*");
        }

        run_executables_in_dir(&executables_dir, &args, &input_buffer);
    }
}
