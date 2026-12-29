use std::env::var_os;
use std::fs::{File, OpenOptions};
use std::io::Result;
use std::path::PathBuf;

pub fn rute() -> PathBuf {
    let home = var_os("HOME")
        .or_else(|| var_os("USERPROFILE"))
        .expect("User folder not found");

    PathBuf::from(home).join(".kvs")
}

pub fn get_or_create_file() -> Result<File> {
    OpenOptions::new().create(true).append(true).open(rute())
}
