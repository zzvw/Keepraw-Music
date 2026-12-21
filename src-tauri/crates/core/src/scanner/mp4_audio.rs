use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::artwork::mp4_defrag::next_header;

pub(super) fn is_audio_only(path: &Path) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    has_audio_without_video(&mut file).unwrap_or(false)
}

/// Boxes visited before giving up on a file. A real one has a handful of
/// tracks; this only bounds what a hostile file can make the walk read.
const MAX_BOXES: usize = 4096;

fn has_audio_without_video<R: Read + Seek>(file: &mut R) -> std::io::Result<bool> {
    let end = file.seek(SeekFrom::End(0))?;
    let mut budget = MAX_BOXES;
    let mut pos = 0;
    while let Some((kind, body, next)) = next_header(file, pos, end)? {
        budget = budget.saturating_sub(1);
        if budget == 0 {
            return Ok(false);
        }
        if &kind == b"moov" {
            let mut at = body;
            let mut audio = false;
            while let Some((kind, body, trak_end)) = next_header(file, at, next)? {
                budget = budget.saturating_sub(1);
                if budget == 0 {
                    return Ok(false);
                }
                if &kind == b"trak" {
                    match track_handler(file, body, trak_end, &mut budget)?.as_ref() {
                        Some(b"soun") => audio = true,
                        Some(b"vide") | None => return Ok(false),
                        _ => {}
                    }
                }
                at = trak_end;
            }
            return Ok(audio && at == next);
        }
        pos = next;
    }
    Ok(false)
}

/// The first child of `[start, end)` of type `kind`: its body and end.
fn find_child<R: Read + Seek>(
    file: &mut R,
    start: u64,
    end: u64,
    kind: &[u8; 4],
    budget: &mut usize,
) -> std::io::Result<Option<(u64, u64)>> {
    let mut at = start;
    while let Some((found, body, child_end)) = next_header(file, at, end)? {
        *budget = budget.saturating_sub(1);
        if *budget == 0 {
            return Ok(None);
        }
        if &found == kind {
            return Ok(Some((body, child_end)));
        }
        at = child_end;
    }
    Ok(None)
}

/// Four bytes at `offset`, if they lie before `end`.
fn read_fourcc<R: Read + Seek>(
    file: &mut R,
    offset: u64,
    end: u64,
) -> std::io::Result<Option<[u8; 4]>> {
    if offset.saturating_add(4) > end {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(offset))?;
    let mut out = [0u8; 4];
    file.read_exact(&mut out)?;
    Ok(Some(out))
}

fn track_handler<R: Read + Seek>(
    file: &mut R,
    trak: u64,
    trak_end: u64,
    budget: &mut usize,
) -> std::io::Result<Option<[u8; 4]>> {
    let Some((mdia, mdia_end)) = find_child(file, trak, trak_end, b"mdia", budget)? else {
        return Ok(None);
    };
    // `hdlr`: version and flags (4), pre_defined (4), handler_type (4).
    let Some((hdlr, hdlr_end)) = find_child(file, mdia, mdia_end, b"hdlr", budget)? else {
        return Ok(None);
    };
    read_fourcc(file, hdlr + 8, hdlr_end)
}
