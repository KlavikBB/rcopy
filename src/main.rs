use std::env;
use std::io::{Error, ErrorKind};
use std::io::prelude::*;
use std::fs::File;
use std::fs::OpenOptions;

fn main() -> std::io::Result<()> {
    let mut args = env::args();
    args.next();
    let input_file_path = match args.next() {
        Some(v) => v,
        None => return Err(Error::new(ErrorKind::InvalidInput, "missing file operand")),
    };
    let output_file_path = match args.next() {
        Some(v) => v,
        None => return Err(Error::new(ErrorKind::InvalidInput, "missing destination file operand")),
    };
    match args.next() {
        Some(_) => return Err(Error::new(ErrorKind::InvalidInput, "too many arguments")),
        None => (),
    };

    let mut input_file = File::open(input_file_path)?;
    let metadata = input_file.metadata()?;
    println!("Len of input file: {:?}", metadata.len());

    let mut output_file = match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output_file_path) {
                    Ok(v) => v,
                    Err(v) => return Err(v),
    };
    let metadata = output_file.metadata()?;
    println!("Is output file exists? {:?}", metadata.is_file());


    let mut buffer = Vec::new();
    let if_bytes = input_file.read_to_end(&mut buffer)?;
    println!("Bytes in input file: {}", if_bytes);

    output_file.write_all(&buffer)?;

    Ok(())
}
