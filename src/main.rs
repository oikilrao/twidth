//! `twidth` command line entry point.

mod detect;
mod error;
mod wrap;

use std::io::{self, Read, Write};
use std::process::ExitCode;

use detect::{Width, DEFAULT_FALLBACK};
use error::WidthError;

const USAGE: &str = "\
twidth - report the terminal width and wrap text to it

Usage: twidth [OPTIONS] [TEXT]

Options:
  -f, --fallback <N>  width used when the environment has none [default: 80]
  -w, --width <N>     skip detection and use N columns
  -p, --print-source  report the winning source on stderr
  -h, --help          show this message
";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("twidth: {err}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<(), WidthError> {
    let options = Options::parse(&args)?;
    if options.help {
        print!("{USAGE}");
        return Ok(());
    }
    let width = options.resolve()?;
    if options.print_source {
        eprintln!("width={} source={}", width.columns, width.source.label());
    }
    let text = match options.text {
        Some(text) => text,
        None => read_stdin()?,
    };
    let lines = wrap::wrap(&text, width.columns)?;
    let mut stdout = io::stdout().lock();
    for line in &lines {
        writeln!(stdout, "{line}").map_err(|_| WidthError::StdoutClosed)?;
    }
    Ok(())
}

fn read_stdin() -> Result<String, WidthError> {
    let mut buffer = String::new();
    io::stdin()
        .read_to_string(&mut buffer)
        .map_err(|err| WidthError::StdinUnreadable(err.to_string()))?;
    Ok(buffer)
}

struct Options {
    fallback: usize,
    width: Option<usize>,
    text: Option<String>,
    print_source: bool,
    help: bool,
}

impl Options {
    fn parse(args: &[String]) -> Result<Self, WidthError> {
        let mut options = Options {
            fallback: DEFAULT_FALLBACK,
            width: None,
            text: None,
            print_source: false,
            help: false,
        };
        let mut index = 0;
        while index < args.len() {
            match args[index].as_str() {
                "-h" | "--help" => options.help = true,
                "-p" | "--print-source" => options.print_source = true,
                "-f" | "--fallback" => {
                    index += 1;
                    let raw = args.get(index).ok_or(WidthError::EmptyFallback)?;
                    options.fallback = detect::parse_width(raw)?;
                }
                "-w" | "--width" => {
                    index += 1;
                    let raw = args.get(index).ok_or(WidthError::EmptyFallback)?;
                    options.width = Some(detect::parse_width(raw)?);
                }
                flag if flag.starts_with('-') && flag.len() > 1 => {
                    return Err(WidthError::UnknownFlag(flag.to_string()));
                }
                text => options.text = Some(text.to_string()),
            }
            index += 1;
        }
        Ok(options)
    }

    fn resolve(&self) -> Result<Width, WidthError> {
        match self.width {
            Some(columns) => Ok(Width { columns, source: detect::Source::Flag }),
            None => detect::resolve(detect::env_override().as_deref(), self.fallback),
        }
    }
}
