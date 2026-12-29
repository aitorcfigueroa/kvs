use crate::file::{get_or_create_file, rute};

use std::io::{Error, ErrorKind, Result, Write};
use std::{fs, process};

pub fn get_command(args: Vec<String>) -> Result<()> {
    match args.first().map(String::as_str) {
        Some("set") => set_key_value(args),
        Some("get") => get_key_value(args),
        Some("rm") => remove_key_value(args)?,
        _ => {
            eprintln!("Command not found");
            process::exit(1);
        }
    }

    Ok(())
}

fn set_key_value(args: Vec<String>) -> () {
    if args.len() == 3 {
        let value = get_value(&args[1]);

        if value.is_ok() {
            return eprintln!("The key is already in use");
        }

        let text = args[1..].join(":");
        let mut file = get_or_create_file().unwrap();
        writeln!(file, "{text}").unwrap();
        println!("Line saved: {text}");
    } else {
        eprintln!("You need to provide a key value pair")
    }
}

fn get_value(key: &str) -> Result<String> {
    let content = fs::read_to_string(rute())?;

    for key_value in content.lines() {
        if let Some((k, value)) = key_value.split_once(':')
            && k == key
        {
            return Ok(value.to_string());
        }
    }

    Err(Error::new(ErrorKind::NotFound, "Key not found"))
}

fn get_key_value(args: Vec<String>) -> () {
    if args.len() > 1 {
        match get_value(&args[1]) {
            Ok(value) => println!("{}", value),
            Err(error) => eprintln!("{}", error),
        }
    } else {
        match fs::read_to_string(rute()) {
            Ok(content) => println!("{content}"),
            Err(error) => eprintln!("{error}"),
        }
    }
}

fn remove_key_value(args: Vec<String>) -> Result<()> {
    if args.len() > 1 {
        let content = fs::read_to_string(rute())?;

        if content.is_empty() {
            println!("Key not found!");
            return Ok(());
        }

        let new_key_values: String = content
            .lines()
            .filter(|line| line.split_once(':').is_none_or(|(key, _)| key != args[1]))
            .map(|line| format!("{line}\n"))
            .collect();

        fs::write(rute(), new_key_values)?;

        println!("Removed key {}", args[1]);
        Ok(())
    } else {
        println!("You didn't pass any key to remove");
        Ok(())
    }
}
