use std::env::args;
use std::error::Error;
use std::fmt::Display;
use std::path::PathBuf;

pub fn usage() {
    print!(
        r###"mlogind {}
{}
A display manager: hosts the mgreet login greeter under a mandir compositor and launches the chosen session.

USAGE: mlogind [OPTIONS] [SUBCOMMAND]

OPTIONS:
    -c, --config <FILE>       A file to replace the default configuration
    -h, --help                Print help information
        --no-log
        --show-config         Print the parsed configuration to be used
        --tty <N>             Override the configured TTY number
        --xsessions <DIR>     Override the path to /usr/share/xsessions
        --wlsessions <DIR>    Override the path to /usr/share/wayland-sessions
        --initial-path <PATH> Override the initial value of the PATH variable
    -V, --version             Print version information

SUBCOMMANDS:
    cache
    envs
    sync-theme   Refresh what mgreet renders from the user's desktop — the
                 validated matugen theme.css, blurred backdrop and avatar —
                 into /var/lib/mgreet. Run privileged.
    help         Print this message or the help of the given subcommand(s)
"###,
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_AUTHORS")
    );
}

pub struct Cli {
    pub no_log: bool,
    pub tty: Option<u8>,
    pub config: Option<PathBuf>,
    pub command: Option<Commands>,
    pub xsessions: Option<PathBuf>,
    pub wlsessions: Option<PathBuf>,
    pub initial_path: Option<String>,
}

pub enum Commands {
    Envs,
    Cache,
    Help,
    ShowConfig,
    SyncTheme,
    Version,
}

#[derive(Debug)]
pub enum CliError {
    MissingArgument(&'static str),
    InvalidTTY,
    InvalidArgument(String),
}

impl Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliError::MissingArgument(flag) => {
                write!(f, "Missing an argument for the given flag '{flag}'")
            }
            CliError::InvalidTTY => {
                write!(f, "Given an invalid TTY number (only 1-12 are allowed)")
            }
            CliError::InvalidArgument(arg) => {
                write!(f, "Given an invalid flag or command '{arg}'")
            }
        }
    }
}

impl Error for CliError {}

impl Cli {
    pub fn parse() -> Result<Self, CliError> {
        let mut cli = Cli {
            no_log: false,
            tty: None,
            config: None,
            command: None,
            xsessions: None,
            wlsessions: None,
            initial_path: None,
        };

        let mut args = args().skip(1).enumerate();
        while let Some((i, arg)) = args.next() {
            match (i, arg.trim()) {
                (0, "envs") => cli.command = Some(Commands::Envs),
                (0, "cache") => cli.command = Some(Commands::Cache),
                (0, "sync-theme") => cli.command = Some(Commands::SyncTheme),
                (0, "help") | (_, "--help") | (_, "-h") => cli.command = Some(Commands::Help),
                (_, "--version") | (_, "-V") => cli.command = Some(Commands::Version),
                (_, "--show-config") => cli.command = Some(Commands::ShowConfig),

                (_, "--no-log") => cli.no_log = true,
                (_, "--tty") => {
                    let (_, arg) = args.next().ok_or(CliError::MissingArgument("tty"))?;
                    let arg = arg.parse().map_err(|_| CliError::InvalidTTY)?;

                    if arg == 0 || arg > 12 {
                        return Err(CliError::InvalidTTY);
                    }

                    cli.tty = Some(arg);
                }
                (_, "--config") | (_, "-c") => {
                    let (_, arg) = args.next().ok_or(CliError::MissingArgument("config"))?;
                    cli.config = Some(PathBuf::from(arg));
                }
                (_, "--xsessions") => {
                    let (_, arg) = args.next().ok_or(CliError::MissingArgument("xsessions"))?;
                    cli.xsessions = Some(PathBuf::from(arg));
                }
                (_, "--wlsessions") => {
                    let (_, arg) = args.next().ok_or(CliError::MissingArgument("wlsessions"))?;
                    cli.wlsessions = Some(PathBuf::from(arg));
                }
                (_, "--initial-path") => {
                    let (_, arg) = args
                        .next()
                        .ok_or(CliError::MissingArgument("initial-path"))?;
                    cli.initial_path = Some(arg);
                }
                (_, arg) => return Err(CliError::InvalidArgument(arg.to_string())),
            }
        }

        Ok(cli)
    }
}
