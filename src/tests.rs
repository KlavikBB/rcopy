use super::*;
use std::io::Cursor;
use std::io::ErrorKind;

pub struct FailingReader {}

impl Read for FailingReader {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        Err(Error::new(ErrorKind::Other, "read test error"))
    }
}

pub struct FailingWriter {}

impl Write for FailingWriter {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(Error::new(ErrorKind::Other, "write test error"))
    }
    fn flush(&mut self) -> Result<(), Error> {
        Ok(())
    }
}

pub struct FailingFlushWriter {}

impl Write for FailingFlushWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        Ok(buf.len())
    }
    fn flush(&mut self) -> Result<(), Error> {
        Err(Error::new(ErrorKind::Other, "flush test error"))
    }
}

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

#[test]
fn test_copy_read_error() {
    let mut buff = FailingReader {};
    let mut vec = Vec::new();
    let res = copy(&mut buff, &mut vec).unwrap_err();
    assert_eq!(res.to_string(), "read test error");
    assert_eq!(res.kind(), ErrorKind::Other);
    assert!(vec.is_empty());
}

#[test]
fn test_copy_write_error() {
    let mut buff = Cursor::new(vec![0, 1, 255, 128, 42, 17]);
    let mut vec = FailingWriter {};

    let res = copy(&mut buff, &mut vec).unwrap_err();
    assert_eq!(res.to_string(), "write test error");
    assert_eq!(res.kind(), ErrorKind::Other);
}

#[test]
fn test_copy_flush_error() {
    let mut buff = Cursor::new(vec![0, 1, 255, 128, 42, 17]);
    let mut vec = FailingFlushWriter {};

    let res = copy(&mut buff, &mut vec).unwrap_err();
    assert_eq!(res.to_string(), "flush test error");
    assert_eq!(res.kind(), ErrorKind::Other);
}
