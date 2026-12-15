use super::*;
use std::cmp;
use std::{io::Cursor, vec};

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

pub struct PartialReader {
    buf: Vec<u8>,
    pos: usize,
}

impl Read for PartialReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let read_lim = 1;
        let mut readble = cmp::min(buf.len(), self.buf.len() - self.pos);
        readble = cmp::min(readble, read_lim);
        buf[0..readble].copy_from_slice(&self.buf[self.pos..self.pos + readble]);
        self.pos = self.pos + readble;
        Ok(readble)
    }
}

pub struct PartialWriter {
    buf: Vec<u8>,
}

impl Write for PartialWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let write_lim = 1;
        let writable = cmp::min(buf.len(), write_lim);
        for i in 0..writable {
            self.buf.push(buf[i]);
        }
        Ok(writable)
    }
    fn flush(&mut self) -> Result<(), Error> {
        Ok(())
    }
}

pub struct InterruptedReader {
    attempts: usize,
}

impl Read for InterruptedReader {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        self.attempts += 1;
        if self.attempts > 3 {
            return Ok(0);
        }
        Err(Error::new(ErrorKind::Interrupted, "interrupt test error"))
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

#[test]
fn test_copy_partial_reads() {
    let mut buff = PartialReader {
        pos: 0,
        buf: vec![0, 1, 255, 128, 42, 17],
    };
    let mut vec = Vec::new();

    assert_eq!(copy(&mut buff, &mut vec).is_ok(), true);
    assert_eq!(buff.buf, vec);
}

#[test]
fn test_copy_partial_writes() {
    let mut buff = Cursor::new(vec![0, 1, 255, 128, 42, 17]);
    let mut vec = PartialWriter { buf: Vec::new() };

    assert_eq!(copy(&mut buff, &mut vec).is_ok(), true);
    assert_eq!(buff.get_ref(), &vec.buf);
}

#[test]
fn test_copy_interrupted_read() {
    let mut buff = InterruptedReader { attempts: 0 };
    let mut vec = Vec::new();

    assert_eq!(copy(&mut buff, &mut vec).is_ok(), true);
    assert_eq!(buff.attempts, 4)
}
