use std::env;
use std::process::ExitCode;

use weifmt::format::{format_units, parse_wei, ETHER_DECIMALS};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 1 {
        eprintln!("usage: weifmt <WEI>");
        return ExitCode::from(2);
    }

    let value = match parse_wei(&args[0]) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };

    match format_units(value, ETHER_DECIMALS, false) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}
