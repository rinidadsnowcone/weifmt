use std::env;
use std::io::{self, BufRead, BufReader};
use std::process::ExitCode;

use weifmt::format::{format_units, parse_wei, ETHER_DECIMALS, MAX_DECIMALS};

const USAGE: &str = r#"weifmt - format wei amounts as decimal ether

Usage:
  weifmt [OPTIONS] <WEI>...
  weifmt [OPTIONS] --stdin

Options:
  -d, --decimals <N>  Output decimals, 0 through 38 (default 18)
      --pad           Keep trailing zeroes
  -s, --suffix <TXT>  Append text after each value
      --stdin         Read one wei value per line from standard input
  -h, --help          Show this help
  -V, --version       Show the version
"#;

#[derive(Debug)]
struct Config {
    decimals: u32,
    pad: bool,
    suffix: String,
    inputs: Vec<String>,
    read_stdin: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }

    if args.iter().any(|arg| arg == "-V" || arg == "--version") {
        println!("weifmt {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let config = match parse_args(args) {
        Ok(config) => config,
        Err(message) => {
            eprintln!("error: {message}\n");
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    match run(&config) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}

fn parse_args(args: Vec<String>) -> Result<Config, String> {
    let mut config = Config {
        decimals: ETHER_DECIMALS,
        pad: false,
        suffix: String::new(),
        inputs: Vec::new(),
        read_stdin: false,
    };

    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        match arg.as_str() {
            "-d" | "--decimals" => {
                index += 1;
                let raw = args
                    .get(index)
                    .ok_or_else(|| format!("{arg} needs a value"))?;
                let value: u32 = raw
                    .parse()
                    .map_err(|_| format!("invalid decimal count: {raw}"))?;
                if value > MAX_DECIMALS {
                    return Err(format!("decimals must be 0 through {MAX_DECIMALS}"));
                }
                config.decimals = value;
            }
            "--pad" => config.pad = true,
            "-s" | "--suffix" => {
                index += 1;
                let raw = args
                    .get(index)
                    .ok_or_else(|| format!("{arg} needs a value"))?;
                config.suffix = raw.clone();
            }
            "--stdin" => config.read_stdin = true,
            other if other.starts_with('-') => {
                return Err(format!("unknown option: {other}"));
            }
            value => config.inputs.push(value.to_string()),
        }
        index += 1;
    }

    if config.read_stdin && !config.inputs.is_empty() {
        return Err("use either positional values or --stdin, not both".to_string());
    }

    if !config.read_stdin && config.inputs.is_empty() {
        return Err("provide at least one wei value or --stdin".to_string());
    }

    Ok(config)
}

fn run(config: &Config) -> Result<(), String> {
    if config.read_stdin {
        let stdin = io::stdin();
        let reader = BufReader::new(stdin.lock());
        return read_stdin(reader, config);
    }

    for input in &config.inputs {
        println!("{}", format_one(input, config)?);
    }

    Ok(())
}

fn read_stdin<R: BufRead>(reader: R, config: &Config) -> Result<(), String> {
    for (index, line) in reader.lines().enumerate() {
        let line = line.map_err(|error| format!("stdin line {}: {error}", index + 1))?;
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        println!("{}", format_one(text, config)?);
    }
    Ok(())
}

fn format_one(input: &str, config: &Config) -> Result<String, String> {
    let value = parse_wei(input).map_err(|error| format!("{input:?}: {error}"))?;
    let mut text =
        format_units(value, config.decimals, config.pad).map_err(|error| error.to_string())?;
    if !config.suffix.is_empty() {
        text.push(' ');
        text.push_str(&config.suffix);
    }
    Ok(text)
}
