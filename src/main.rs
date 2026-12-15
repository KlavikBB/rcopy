use std::env;
use std::fs;
use std::fs::File;
use std::fs::OpenOptions;
use std::io::prelude::*;
use std::io::{Error, ErrorKind};
use std::mem::drop;

fn delete_file(file: File, file_path: &String, error: Error) -> std::io::Result<()> {
    drop(file);
    match fs::remove_file(&file_path) {
        Ok(_) => (),
        Err(v) => eprintln!("{}", v),
    };
    return Err(error);
}

fn copy(input: &mut impl Read, output: &mut impl Write) -> std::io::Result<()> {
    let mut buffer = [0; 10000];
    loop {
        match input.read(&mut buffer) {
            Ok(v) => {
                if v == 0 {
                    return output.flush();
                } else {
                    output.write_all(&buffer[..v])?;
                }
            }
            Err(v) => {
                if v.kind() == ErrorKind::Interrupted {
                    continue;
                } else {
                    return Err(v);
                }
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    let mut args = env::args();
    args.next();
    let input_file_path = match args.next() {
        Some(v) => v,
        None => return Err(Error::new(ErrorKind::InvalidInput, "missing file operand")),
    };
    let output_file_path = match args.next() {
        Some(v) => v,
        None => {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "missing destination file operand",
            ));
        }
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
        .open(&output_file_path)
    {
        Ok(v) => v,
        Err(v) => return Err(v),
    };

    match copy(&mut input_file, &mut output_file) {
        Ok(_) => (),
        Err(v) => return delete_file(output_file, &output_file_path, v),
    }

    match output_file.sync_all() {
        Ok(_) => {
            println!("File copied successfully");
            return Ok(());
        }
        Err(v) => return delete_file(output_file, &output_file_path, v),
    }
}

#[cfg(test)]
mod tests;
