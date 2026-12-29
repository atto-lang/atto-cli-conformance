use std::{path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [root] = args.as_slice() else {
        eprintln!("usage: atto-cli-layout COMPONENT_CHECKOUT");
        return ExitCode::from(2);
    };
    match atto_cli_conformance::layout::check(&PathBuf::from(root)) {
        Ok(()) => {
            println!("LAYOUT_ONLY_PASS: no compilation, release or interface authorization implied");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(1)
        }
    }
}
