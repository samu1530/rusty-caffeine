//! Command line, with the same options and forms as PowerToys Awake.

use crate::time;
use crate::window::Page;

pub const HELP: &str = "\
Rusty Caffeine, a replacement for PowerToys Awake written in Rust

Usage:
  rusty-caffeine [options]

With no options, starts in Off. Click the tray icon to turn it on.

Options:
  -c, --use-pt-config     Share settings with PowerToys (how PowerToys starts Awake)
  -d, --display-on        Keep the screen on too
  -t, --time-limit <sec>  Keep awake for this many seconds
  -p, --pid <pid>         Exit when this process ends
  -e, --expire-at <time>  Keep awake until this date and/or time
  -u, --use-parent-pid    Exit when the process that started this one ends
  --version               Show the version
  -?, -h, --help          Show this help
";

#[derive(Debug, Default, PartialEq)]
pub struct Cli {
    pub use_config: bool,
    pub display_on: bool,
    /// Seconds; 0 means no limit.
    pub time_limit: u32,
    /// 0 means not set.
    pub pid: i32,
    /// FILETIME
    pub expire_at: Option<u64>,
    pub use_parent_pid: bool,
}

#[derive(Debug, PartialEq)]
pub enum Command {
    Run(Cli),
    /// The settings window. Only meant for the app itself, so it isn't in the help.
    Settings { page: Page, powertoys: bool },
    Help,
    Version,
}

#[derive(Clone, Copy, PartialEq)]
enum Opt {
    Config,
    Display,
    Time,
    Pid,
    Expire,
    Parent,
}

impl Opt {
    fn find(name: &str) -> Option<Opt> {
        Some(match name {
            "--use-pt-config" | "-c" => Opt::Config,
            "--display-on" | "-d" => Opt::Display,
            "--time-limit" | "-t" => Opt::Time,
            "--pid" | "-p" => Opt::Pid,
            "--expire-at" | "-e" => Opt::Expire,
            "--use-parent-pid" | "-u" => Opt::Parent,
            _ => return None,
        })
    }

    fn is_flag(self) -> bool {
        matches!(self, Opt::Config | Opt::Display | Opt::Parent)
    }
}

/// Splits `--pid`, `--pid=5`, `--pid:5`, `-p5` and `-cd` into options and an attached value.
fn split(arg: &str) -> Option<(Vec<Opt>, Option<&str>)> {
    if let Some(opt) = Opt::find(arg) {
        return Some((vec![opt], None));
    }
    if let Some((name, value)) = arg.split_once(['=', ':']) {
        if let Some(opt) = Opt::find(name) {
            return Some((vec![opt], Some(value)));
        }
    }
    let letters = arg.strip_prefix('-').filter(|rest| !rest.starts_with('-'))?;
    let flags: Option<Vec<Opt>> = letters
        .chars()
        .map(|c| Opt::find(&format!("-{c}")).filter(|opt| opt.is_flag()))
        .collect();
    if let Some(flags) = flags.filter(|flags| !flags.is_empty()) {
        return Some((flags, None));
    }
    let opt = Opt::find(arg.get(..2)?)?;
    (!opt.is_flag()).then(|| (vec![opt], Some(&arg[2..])))
}

fn parse_bool(text: &str) -> Option<bool> {
    match text.to_ascii_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

pub fn parse(args: &[String]) -> Result<Command, String> {
    let is_help = |a: &String| {
        ["--help", "-h", "-?", "/h", "/?"].iter().any(|help| a.eq_ignore_ascii_case(help))
    };
    if args.iter().any(is_help) {
        return Ok(Command::Help);
    }
    if args.iter().any(|a| a == "--version") {
        return Ok(Command::Version);
    }

    if args.first().is_some_and(|a| a == "--settings") {
        let page = args.get(1).map(|name| Page::parse(name)).unwrap_or_default();
        let powertoys = args.iter().any(|a| a == "--powertoys");
        return Ok(Command::Settings { page, powertoys });
    }

    let mut cli = Cli::default();
    let mut args = args.iter().map(String::as_str).peekable();
    while let Some(arg) = args.next() {
        let (opts, attached) =
            split(arg).ok_or_else(|| format!("Unrecognized command or argument '{arg}'."))?;
        if opts[0].is_flag() {
            let on = match attached {
                Some(text) => {
                    parse_bool(text).ok_or_else(|| format!("'{text}' is not true or false."))?
                }
                // `-d false` works too, but any other word belongs to the next option.
                None => match args.peek().and_then(|next| parse_bool(next)) {
                    Some(on) => {
                        args.next();
                        on
                    }
                    None => true,
                },
            };
            for opt in opts {
                match opt {
                    Opt::Config => cli.use_config = on,
                    Opt::Display => cli.display_on = on,
                    _ => cli.use_parent_pid = on,
                }
            }
            continue;
        }
        let value = attached.or_else(|| args.next_if(|next| split(next).is_none()));
        let value = value.unwrap_or("").trim();
        match opts[0] {
            Opt::Time => {
                cli.time_limit = value.parse().map_err(|_| {
                    format!("The time limit '{value}' is not a whole number of seconds.")
                })?;
            }
            Opt::Pid if !value.is_empty() => {
                cli.pid =
                    value.parse().map_err(|_| format!("The PID '{value}' is not a number."))?;
            }
            Opt::Expire if !value.is_empty() => {
                cli.expire_at = Some(
                    time::parse(value)
                        .ok_or_else(|| format!("'{value}' is not a date and time."))?,
                );
            }
            _ => {}
        }
    }
    Ok(Command::Run(cli))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> Result<Command, String> {
        parse(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
    }

    fn cli(args: &[&str]) -> Cli {
        match run(args) {
            Ok(Command::Run(cli)) => cli,
            other => panic!("{args:?} gave {other:?}"),
        }
    }

    #[test]
    fn powertoys_launch() {
        let expected = Cli { use_config: true, pid: 6384, ..Cli::default() };
        assert_eq!(cli(&["--use-pt-config", "--pid", "6384"]), expected);
    }

    #[test]
    fn value_forms() {
        for args in [
            &["--time-limit", "36000"][..],
            &["--time-limit=36000"],
            &["--time-limit:36000"],
            &["-t", "36000"],
            &["-t36000"],
        ] {
            assert_eq!(cli(args).time_limit, 36000, "{args:?}");
        }
    }

    #[test]
    fn flag_forms() {
        assert!(cli(&["-d"]).display_on);
        assert!(!cli(&["--display-on", "false"]).display_on);
        assert!(!cli(&["--display-on=False"]).display_on);
        let both = cli(&["-cd", "-p", "5"]);
        assert!(both.use_config && both.display_on && both.pid == 5);
        let parent = cli(&["-d", "-u"]);
        assert!(parent.display_on && parent.use_parent_pid);
    }

    #[test]
    fn expiry() {
        let spaced = cli(&["--expire-at", "17:00:00"]).expire_at;
        assert!(spaced.is_some());
        assert_eq!(cli(&["--expire-at=17:00:00"]).expire_at, spaced);
        assert_eq!(cli(&["-e", "2026-10-18T12:45:14Z"]).expire_at.unwrap() % time::FT_SEC, 0);
        assert_eq!(cli(&["--expire-at", "-d"]).expire_at, None);
    }

    #[test]
    fn errors_help_and_version() {
        for args in
            [&["--time-limit", "-5"][..], &["-t"], &["--pid", "abc"], &["--what"], &["-e", "soon"]]
        {
            assert!(run(args).is_err(), "{args:?}");
        }
        assert_eq!(run(&["-d", "-?"]), Ok(Command::Help));
        assert_eq!(run(&["--version"]), Ok(Command::Version));
        assert_eq!(run(&[]), Ok(Command::Run(Cli::default())));
    }

    #[test]
    fn settings_window() {
        let settings = |page, powertoys| Ok(Command::Settings { page, powertoys });
        assert_eq!(run(&["--settings"]), settings(Page::General, false));
        let args = ["--settings", "Timers", "--powertoys"];
        assert_eq!(run(&args), settings(Page::Timers, true));
    }
}
