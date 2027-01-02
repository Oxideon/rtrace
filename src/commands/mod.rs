use crate::cli::args::CliArgs;

pub mod git;
pub mod help;
pub mod init;

pub fn dispatch(args: CliArgs) -> Result<(), String> {
    match args.command.as_deref() {
        None | Some("help") => {
            help::run(args.positional.first().map(String::as_str));
            Ok(())
        }
        Some("init") | Some("i") => {
            init::run_init();
            Ok(())
        }
        Some("git") => {
            if let Err(e) = git::scan_git() {
                eprintln!("Error scanning git history:\n{e}");
            }
            Ok(())
        }
        Some(other) => {
            help::run(None);
            Err(format!("\nUnknown or unimplemented command: {other}"))
        }
    }
}
