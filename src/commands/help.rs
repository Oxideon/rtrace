pub fn run(topic: Option<&str>) {
    match topic {
        Some("help") | None => print_help(),
        Some(unknown) => {
            eprintln!("error: unknown help topic '{unknown}'");
            eprintln!("Run 'rtrace help' for usage information.");
        }
    }
}

fn print_help() {
    println!(
        r#"
  ██████╗ ████████╗██████╗  █████╗  ██████╗███████╗
  ██╔══██╗╚══██╔══╝██╔══██╗██╔══██╗██╔════╝██╔════╝
  ██████╔╝   ██║   ██████╔╝███████║██║     █████╗
  ██╔══██╗   ██║   ██╔══██╗██╔══██║██║     ██╔══╝
  ██║  ██║   ██║   ██║  ██║██║  ██║╚██████╗███████╗
  ╚═╝  ╚═╝   ╚═╝   ╚═╝  ╚═╝╚═╝  ╚═╝ ╚═════╝╚══════╝

  Rust-native security auditing for software repositories.

  USAGE:
      rtrace <COMMAND> [OPTIONS] [PATH]
      rtrace help [COMMAND]

  COMMANDS:
      scan        Run security scans against a repository
      secrets     Detect potentially exposed credentials and secrets
      files       Identify potentially sensitive files
      git         Inspect Git history for historical exposures
      config      Audit security-related configurations
      report      Generate and inspect security reports
      rules       Manage detection rules
      init        Initialize RTRACE configuration

  OPTIONS:
      -h, --help       Print help information
      -V, --version    Print version information
      -v, --verbose    Enable verbose output
      -q, --quiet      Suppress non-essential output
      --no-color       Disable colored terminal output

  EXAMPLES:
      rtrace scan .
      rtrace secrets ./my-project
      rtrace files . --hidden
      rtrace history .
      rtrace config .
      rtrace scan . --format json --output report.json

  MORE INFORMATION:
      rtrace help <COMMAND>    Show help for a specific command
      rtrace --version         Show version information

  RTRACE — Inspect. Detect. Understand.
"#
    );
}
