use std::env;
use std::fs;
use std::fs::File;
use std::fs::OpenOptions;
use std::io::Cursor;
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
                    return Ok(());
                } else {
                    output.write_all(&buffer[..v])?;
                }
            }
            Err(v) => return Err(v),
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
mod tests {
    use super::*;

    #[test]
    fn test_copy_empty() {
        let mut buff = Cursor::new(vec![0; 0]);
        let mut vec = Vec::new();
        assert_eq!(copy(&mut buff, &mut vec).is_ok(), true);
        assert_eq!(buff.get_ref(), &vec);
    }

    #[test]
    fn test_copy_small() {
        let mut buff = Cursor::new(vec![5; 3]);
        let mut vec = Vec::new();
        assert_eq!(copy(&mut buff, &mut vec).is_ok(), true);
        assert_eq!(buff.get_ref(), &vec);
    }

    #[test]
    fn test_copy_exact_buffer_size() {
        let mut buff = Cursor::new(vec![3; 10000]);
        let mut vec = Vec::new();
        assert_eq!(copy(&mut buff, &mut vec).is_ok(), true);
        assert_eq!(buff.get_ref(), &vec);
    }

    #[test]
    fn test_copy_partial_last_block() {
        let mut buff = Cursor::new(vec![3; 10001]);
        let mut vec = Vec::new();
        assert_eq!(copy(&mut buff, &mut vec).is_ok(), true);
        assert_eq!(buff.get_ref(), &vec);
    }

    #[test]
    fn test_copy_multiple_blocks() {
        let mut buff = Cursor::new(vec![3; 25000]);
        let mut vec = Vec::new();
        assert_eq!(copy(&mut buff, &mut vec).is_ok(), true);
        assert_eq!(buff.get_ref(), &vec);
    }

    #[test]
    fn test_copy_mixed_bytes() {
        let mut buff = Cursor::new(vec![0, 1, 255, 128, 42, 17]);
        let reference = buff.get_mut();
        for i in 0..1000 {
            reference.push((i % 256) as u8);
        }
        let mut vec = Vec::new();
        assert_eq!(copy(&mut buff, &mut vec).is_ok(), true);
        assert_eq!(buff.get_ref(), &vec);
    }
}
