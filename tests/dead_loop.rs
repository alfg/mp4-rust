//! Regression tests for the zero-size box dead-loop.
//!
//! A box header whose 32-bit size field is 0 means "this box extends to the end
//! of the file" (ISO/IEC 14496-12). The top-level reader already guards against
//! it, but the container boxes (`moov`, `trak`, `stbl`, ...) read their children
//! in the same way and did not. A zero-size child made `skip_box`/`skip_bytes_to`
//! seek back to the start of the box without advancing, so `while current < end`
//! spun forever at 100% CPU on a crafted or corrupted file.
//!
//! These tests build such a file in memory and assert that `read_header` simply
//! returns instead of hanging.

use mp4::Mp4Reader;
use std::io::Cursor;

fn box_bytes(size: u32, typ: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(&size.to_be_bytes());
    v.extend_from_slice(typ);
    v.extend_from_slice(payload);
    v
}

/// A minimal `ftyp` box so the reader gets past its presence check.
fn ftyp() -> Vec<u8> {
    box_bytes(16, b"ftyp", b"isom\0\0\0\0")
}

fn read(bytes: &[u8]) {
    let size = bytes.len() as u64;
    // Must return rather than loop forever.
    let _ = Mp4Reader::read_header(Cursor::new(bytes), size);
}

#[test]
fn zero_size_box_inside_moov_does_not_dead_loop() {
    // moov holding a single child whose size field is 0 and whose type is
    // unknown, so it falls into the `_ => skip_box` arm.
    let mut moov_payload = Vec::new();
    moov_payload.extend_from_slice(&box_bytes(0, b"\0\0\0\0", b""));
    let moov = box_bytes(8 + moov_payload.len() as u32, b"moov", &moov_payload);

    let mut file = ftyp();
    file.extend_from_slice(&moov);
    read(&file);
}

#[test]
fn zero_size_box_inside_trak_does_not_dead_loop() {
    // ftyp + moov { trak { <zero-size unknown> } }. The hang would occur while
    // trak reads its children, before any validity check.
    let mut trak_payload = Vec::new();
    trak_payload.extend_from_slice(&box_bytes(0, b"\0\0\0\0", b""));
    let trak = box_bytes(8 + trak_payload.len() as u32, b"trak", &trak_payload);

    let moov = box_bytes(8 + trak.len() as u32, b"moov", &trak);

    let mut file = ftyp();
    file.extend_from_slice(&moov);
    read(&file);
}

#[test]
fn zero_size_box_at_top_level_does_not_dead_loop() {
    // The top-level reader already guards this; keep a test so it stays guarded.
    let mut file = ftyp();
    file.extend_from_slice(&box_bytes(0, b"\0\0\0\0", b""));
    read(&file);
}
