use std::env;
use std::fs;
use std::fs::File;
use std::fs::OpenOptions;
use std::io::prelude::*;
use std::io::{Error, ErrorKind};
use std::mem::drop;

fn cleanup_failed_copy(
    output_file: File,
    output_path: &String,
    original_error: Error,
) -> std::io::Result<()> {
    drop(output_file);
    match fs::remove_file(output_path) {
        Ok(_) => (),
        Err(err) => eprintln!("{}", err),
    };
    Err(original_error)
}

fn copy(input: &mut impl Read, output: &mut impl Write) -> std::io::Result<()> {
    let mut buffer = [0; 10000];
    loop {
        match input.read(&mut buffer) {
            Ok(bytes_read) => {
                if bytes_read == 0 {
                    return output.flush();
                } else {
                    output.write_all(&buffer[..bytes_read])?;
                }
            }
            Err(err) => {
                if err.kind() == ErrorKind::Interrupted {
                    continue;
                } else {
                    return Err(err);
                }
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    let mut args = env::args();
    args.next();
    let input_path = match args.next() {
        Some(path) => path,
        None => return Err(Error::new(ErrorKind::InvalidInput, "missing file operand")),
    };
    let output_path = match args.next() {
        Some(path) => path,
        None => {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "missing destination file operand",
            ));
        }
    };
    if args.next().is_some() {
        return Err(Error::new(ErrorKind::InvalidInput, "too many arguments"));
    }

    let mut input_file = File::open(input_path)?;
    let metadata = input_file.metadata()?;
    println!("Len of input file: {:?}", metadata.len());

    let mut output_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&output_path)?;

    match copy(&mut input_file, &mut output_file) {
        Ok(_) => (),
        Err(err) => return cleanup_failed_copy(output_file, &output_path, err),
    }

    match output_file.sync_all() {
        Ok(_) => {
            println!("File copied successfully");
            Ok(())
        }
        Err(err) => cleanup_failed_copy(output_file, &output_path, err),
    }
}

#[cfg(test)]
mod tests;
