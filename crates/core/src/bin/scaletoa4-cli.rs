use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let files: Vec<String> = std::env::args().skip(1).collect();
    if files.is_empty() {
        eprintln!("usage: scaletoa4-cli <file>...");
        return ExitCode::FAILURE;
    }
    let mut failed = false;
    for file in files {
        let path = PathBuf::from(&file);
        match scaletoa4_core::fit_file(&path) {
            Ok(output) => println!("{}", output.display()),
            Err(error) => {
                eprintln!("{file}: {error}");
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
