// Host implementation of the platform declarations of Salvo module `fs.host`.
//
// Generated once by `salvo platform generate`; the compiler never writes
// this file again — it is yours. Nothing here is checked by Salvo: rustc
// checks it, against the traits the backend generates from the
// `platform handler` declarations.

use crate::std_fs::*;
use crate::std_fs_host::*;
use crate::std_core_result::Result;

use std::io::{BufReader, BufWriter};

/// The droppable failure kinds, as the generated enum (`fs.FsError`; its
/// `Streaming` arm is never the host's to report — a stream failure surfaces
/// through `stream.host`).
type Kind = FsError;

fn not_found(path: &str) -> Kind {
    FsError::NotFound(NotFound { path: path.to_string() })
}
fn permission_denied(path: &str) -> Kind {
    FsError::PermissionDenied(PermissionDenied { path: path.to_string() })
}
fn already_exists(path: &str) -> Kind {
    FsError::AlreadyExists(AlreadyExists { path: path.to_string() })
}
fn not_a_directory(path: &str) -> Kind {
    FsError::NotADirectory(NotADirectory { path: path.to_string() })
}
fn io_error(path: &str, message: String) -> Kind {
    FsError::IoError(IoError { path: path.to_string(), message })
}

/// The one place an `std::io::Error` becomes a Salvo kind. ENOTDIR has no
/// stable `ErrorKind`, so it is read from the raw OS code.
fn kind_of(path: &str, e: &std::io::Error) -> Kind {
    match e.kind() {
        std::io::ErrorKind::NotFound => not_found(path),
        std::io::ErrorKind::PermissionDenied => permission_denied(path),
        std::io::ErrorKind::AlreadyExists => already_exists(path),
        _ if e.raw_os_error() == Some(20) => not_a_directory(path),
        _ => io_error(path, e.to_string()),
    }
}

fn err_long(kind: Kind) -> Result<i64, Kind> {
    Result::Err(kind)
}
fn err_unit(kind: Kind) -> Result<(), Kind> {
    Result::Err(kind)
}

// `platform handler HostRawFs` — the compiler SERIALIZES this instance; it
// holds nothing of its own now. What it opens goes into the runtime's stream
// table [stream-table], where `stream.host`'s `HostRawStreams` reads it.
pub struct HostRawFs {}

impl HostRawFs {
    pub fn new() -> Self {
        Self {}
    }
}

impl crate::std_fs_host::RawFsPlatform for HostRawFs {
    fn raw_open_read(&mut self, path: &str) -> Result<i64, Kind> {
        match std::fs::File::open(path) {
            Ok(file) => Result::Ok(crate::hoststreams::salvo_stream_register_in(
                path.to_string(),
                Box::new(BufReader::new(file)),
                0,
            )),
            Err(e) => err_long(kind_of(path, &e)),
        }
    }

    fn raw_open_read_at(&mut self, path: &str, offset: i64) -> Result<i64, Kind> {
        match std::fs::File::open(path) {
            Ok(mut file) => {
                use std::io::Seek;
                if let Err(e) = file.seek(std::io::SeekFrom::Start(offset.max(0) as u64)) {
                    return err_long(kind_of(path, &e));
                }
                Result::Ok(crate::hoststreams::salvo_stream_register_in(
                    path.to_string(),
                    Box::new(BufReader::new(file)),
                    offset.max(0),
                ))
            }
            Err(e) => err_long(kind_of(path, &e)),
        }
    }

    fn raw_open_write(&mut self, path: &str) -> Result<i64, Kind> {
        match std::fs::File::create(path) {
            Ok(file) => Result::Ok(crate::hoststreams::salvo_stream_register_out(
                path.to_string(),
                Box::new(BufWriter::new(file)),
                0,
            )),
            Err(e) => err_long(kind_of(path, &e)),
        }
    }

    fn raw_open_append(&mut self, path: &str) -> Result<i64, Kind> {
        match std::fs::OpenOptions::new().append(true).create(true).open(path) {
            Ok(file) => {
                let position = file.metadata().map(|m| m.len() as i64).unwrap_or(0);
                Result::Ok(crate::hoststreams::salvo_stream_register_out(
                    path.to_string(),
                    Box::new(BufWriter::new(file)),
                    position,
                ))
            }
            Err(e) => err_long(kind_of(path, &e)),
        }
    }

    fn raw_exists(&mut self, path: &str) -> bool {
        std::path::Path::new(path).exists()
    }

    fn raw_metadata(&mut self, path: &str) -> Result<FileInfo, Kind> {
        match std::fs::metadata(path) {
            Ok(m) => Result::Ok(FileInfo {
                size: m.len() as i64,
                is_dir: m.is_dir(),
            }),
            Err(e) => Result::Err(kind_of(path, &e)),
        }
    }

    fn raw_list_dir(&mut self, path: &str) -> Result<Vec<String>, Kind> {
        let entries = match std::fs::read_dir(path) {
            Ok(entries) => entries,
            Err(e) => return Result::Err(kind_of(path, &e)),
        };
        let mut names = Vec::new();
        for entry in entries {
            match entry {
                Ok(entry) => names.push(entry.file_name().to_string_lossy().to_string()),
                Err(e) => return Result::Err(kind_of(path, &e)),
            }
        }
        // Directory order is the host's; sorting makes the two backends agree.
        names.sort();
        Result::Ok(names)
    }

    fn raw_create_dirs(&mut self, path: &str) -> Result<(), Kind> {
        match std::fs::create_dir_all(path) {
            Ok(()) => Result::Ok(()),
            Err(e) => err_unit(kind_of(path, &e)),
        }
    }

    fn raw_delete(&mut self, path: &str) -> Result<(), Kind> {
        let is_dir = std::fs::metadata(path).map(|m| m.is_dir()).unwrap_or(false);
        let result = if is_dir {
            std::fs::remove_dir(path)
        } else {
            std::fs::remove_file(path)
        };
        match result {
            Ok(()) => Result::Ok(()),
            Err(e) => err_unit(kind_of(path, &e)),
        }
    }

    fn raw_rename_path(&mut self, from: &str, to: &str) -> Result<(), Kind> {
        match std::fs::rename(from, to) {
            Ok(()) => Result::Ok(()),
            Err(e) => err_unit(kind_of(from, &e)),
        }
    }
}
