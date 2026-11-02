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

    let mut buffer = [0; 10000];
    loop {

        let if_bytes = input_file.read(&mut buffer)?;
        if if_bytes == 0 {
            break;
        }

        output_file.write_all(&buffer[..if_bytes])?;
    }

    Ok(())
}
