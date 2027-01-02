use std::{env, path::PathBuf, process};

fn main() {
    let output = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/pnoira-bundle"));

    match cef::build_util::win::build_bundle(&output, "pnoira", false) {
        Ok(executable) => {
            println!("PNOIRA sandboxed bundle created: {}", executable.display());
        }
        Err(error) => {
            eprintln!("Failed to package PNOIRA: {error}");
            process::exit(1);
        }
    }
}
