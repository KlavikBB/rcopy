use super::*;
use std::cmp;
use std::{io::Cursor, vec};

struct FailingReader {}

impl Read for FailingReader {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        Err(Error::other("read test error"))
    }
}

struct FailingWriter {}

impl Write for FailingWriter {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(Error::other("write test error"))
    }
    fn flush(&mut self) -> Result<(), Error> {
        Ok(())
    }
}

struct FailingFlushWriter {}

impl Write for FailingFlushWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        Ok(buf.len())
    }
    fn flush(&mut self) -> Result<(), Error> {
        Err(Error::other("flush test error"))
    }
}

struct PartialReader {
    data: Vec<u8>,
    position: usize,
}

impl Read for PartialReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let read_limit = 1;
        let mut bytes_to_read = cmp::min(buf.len(), self.data.len() - self.position);
        bytes_to_read = cmp::min(bytes_to_read, read_limit);
        buf[0..bytes_to_read]
            .copy_from_slice(&self.data[self.position..self.position + bytes_to_read]);
        self.position += bytes_to_read;
        Ok(bytes_to_read)
    }
}

struct PartialWriter {
    data: Vec<u8>,
}

impl Write for PartialWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let write_limit = 1;
        let bytes_to_write = cmp::min(buf.len(), write_limit);
        for i in buf.iter().take(bytes_to_write) {
            self.data.push(*i);
        }
        Ok(bytes_to_write)
    }
    fn flush(&mut self) -> Result<(), Error> {
        Ok(())
    }
}

struct InterruptedReader {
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
    let mut reader = Cursor::new(vec![0; 0]);
    let mut writer = Vec::new();
    assert!(copy(&mut reader, &mut writer).is_ok());
    assert_eq!(reader.get_ref(), &writer);
}

#[test]
fn test_copy_small() {
    let mut reader = Cursor::new(vec![5; 3]);
    let mut writer = Vec::new();
    assert!(copy(&mut reader, &mut writer).is_ok());
    assert_eq!(reader.get_ref(), &writer);
}

#[test]
fn test_copy_exact_buffer_size() {
    let mut reader = Cursor::new(vec![3; 10000]);
    let mut writer = Vec::new();
    assert!(copy(&mut reader, &mut writer).is_ok());
    assert_eq!(reader.get_ref(), &writer);
}

#[test]
fn test_copy_partial_last_block() {
    let mut reader = Cursor::new(vec![3; 10001]);
    let mut writer = Vec::new();
    assert!(copy(&mut reader, &mut writer).is_ok());
    assert_eq!(reader.get_ref(), &writer);
}

#[test]
fn test_copy_multiple_blocks() {
    let mut reader = Cursor::new(vec![3; 25000]);
    let mut writer = Vec::new();
    assert!(copy(&mut reader, &mut writer).is_ok());
    assert_eq!(reader.get_ref(), &writer);
}

#[test]
fn test_copy_mixed_bytes() {
    let mut reader = Cursor::new(vec![0, 1, 255, 128, 42, 17]);
    let data = reader.get_mut();
    for i in 0..1000 {
        data.push((i % 256) as u8);
    }
    let mut writer = Vec::new();
    assert!(copy(&mut reader, &mut writer).is_ok());
    assert_eq!(reader.get_ref(), &writer);
}

#[test]
fn test_copy_read_error() {
    let mut reader = FailingReader {};
    let mut writer = Vec::new();
    let err = copy(&mut reader, &mut writer).unwrap_err();
    assert_eq!(err.to_string(), "read test error");
    assert_eq!(err.kind(), ErrorKind::Other);
    assert!(writer.is_empty());
}

#[test]
fn test_copy_write_error() {
    let mut reader = Cursor::new(vec![0, 1, 255, 128, 42, 17]);
    let mut writer = FailingWriter {};

    let err = copy(&mut reader, &mut writer).unwrap_err();
    assert_eq!(err.to_string(), "write test error");
    assert_eq!(err.kind(), ErrorKind::Other);
}

#[test]
fn test_copy_flush_error() {
    let mut reader = Cursor::new(vec![0, 1, 255, 128, 42, 17]);
    let mut writer = FailingFlushWriter {};

    let err = copy(&mut reader, &mut writer).unwrap_err();
    assert_eq!(err.to_string(), "flush test error");
    assert_eq!(err.kind(), ErrorKind::Other);
}

#[test]
fn test_copy_partial_reads() {
    let mut reader = PartialReader {
        position: 0,
        data: vec![0, 1, 255, 128, 42, 17],
    };
    let mut writer = Vec::new();

    assert!(copy(&mut reader, &mut writer).is_ok());
    assert_eq!(reader.data, writer);
}

#[test]
fn test_copy_partial_writes() {
    let mut reader = Cursor::new(vec![0, 1, 255, 128, 42, 17]);
    let mut writer = PartialWriter { data: Vec::new() };

    assert!(copy(&mut reader, &mut writer).is_ok());
    assert_eq!(reader.get_ref(), &writer.data);
}

#[test]
fn test_copy_interrupted_read() {
    let mut reader = InterruptedReader { attempts: 0 };
    let mut writer = Vec::new();

    assert!(copy(&mut reader, &mut writer).is_ok());
    assert_eq!(reader.attempts, 4)
}
