use bytemuck::{Pod, Zeroable};

use crate::midi::MIDIColor;

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
pub struct MorphisNoteGpu {
    pub start_time: i32,
    pub end_time: i32,
    pub color: i32,
}

pub struct MorphisBlock {
    pub start_time: u32,
    pub end_time: u32,
    pub notes: Vec<MorphisNoteGpu>,
}

#[allow(dead_code)]
pub struct MorphisNoteData {
    pub start_time: u32,
    pub end_time: u32,
    pub color: MIDIColor,
}

impl MorphisBlock {
    /// Binary search to find the note playing at the given time.
    /// Notes are sorted by start_time. We find the last note whose start_time <= time
    /// and whose end_time > time.
    pub fn get_note_at(&self, time: u32) -> Option<MorphisNoteData> {
        if self.notes.is_empty() {
            return None;
        }

        // Binary search for the last note with start_time <= time
        let mut lo = 0usize;
        let mut hi = self.notes.len();
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.notes[mid].start_time <= time as i32 {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        // lo is now the first note with start_time > time
        // The candidate is lo - 1 (if it exists)

        if lo == 0 {
            return None;
        }

        let note = &self.notes[lo - 1];
        if note.start_time <= time as i32 && note.end_time > time as i32 {
            Some(MorphisNoteData {
                start_time: note.start_time as u32,
                end_time: note.end_time as u32,
                color: MIDIColor::from_u32(note.color as u32),
            })
        } else {
            None
        }
    }

    /// Get the number of notes that started before the given time.
    /// Since notes are sorted by start_time, the binary search position IS the count.
    pub fn get_notes_passed_at(&self, time: i32) -> u32 {
        if self.notes.is_empty() {
            return 0;
        }

        // Binary search: find first note with start_time > time
        let mut lo = 0usize;
        let mut hi = self.notes.len();
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.notes[mid].start_time <= time {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo as u32
    }
}
