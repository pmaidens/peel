#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();

    if args
        .first()
        .is_some_and(|arg| arg == OsStr::new("--service"))
    {
        return run_service(&args[1..]);
    }

    peel_desktop::run();
    ExitCode::SUCCESS
}

fn run_service(args: &[std::ffi::OsString]) -> ExitCode {
    let Some(command) = args.first().and_then(|arg| arg.to_str()) else {
        eprintln!("missing service command");
        return ExitCode::from(2);
    };

    match command {
        "extract-to-sibling" => {
            let archives = args.iter().skip(1).map(PathBuf::from).collect::<Vec<_>>();
            if archives.is_empty() {
                eprintln!("no archives provided");
                return ExitCode::from(2);
            }

            match peel_desktop::extract_archives_to_sibling(&archives) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(1)
                }
            }
        }
        unknown => {
            eprintln!("unknown service command: {unknown}");
            ExitCode::from(2)
        }
    }
}
