mod commands;
mod file;

use std::env::args;
use std::io::Result;

fn main() -> Result<()> {
    let args: Vec<String> = args().skip(1).collect();

    commands::get_command(args)
}
