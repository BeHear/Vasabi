pub mod blocks;

use std::{path::PathBuf, sync::Arc, thread};
use time::Duration;

use midi_toolkit::{
    events::{Event, MIDIEventEnum},
    io::MIDIFile as TKMIDIFile,
    pipe,
    sequence::{
        event::{cancel_tempo_events, scale_event_time, Delta, EventBatch, Track},
        unwrap_items, TimeCaster,
    },
};

use crate::{
    audio_playback::WasabiAudioPlayer,
    gui::window::WasabiError,
    midi::{
        audio::ram::InRamAudioPlayer,
        open_file_and_signature,
        shared::{audio::CompressedAudio, timer::TimeKeeper},
        MIDIColor,
    },
    settings::MidiSettings,
};

use self::blocks::MorphisBlock;

use super::{MIDIFileBase, MIDIFileStats, MIDIFileUniqueSignature};

pub struct MorphisMIDIFile {
    blocks: Vec<MorphisBlock>,
    timer: TimeKeeper,
    length: f64,
    note_count: u64,
    ticks_per_second: u32,
    signature: MIDIFileUniqueSignature,
}

#[derive(Clone, PartialEq, Eq)]
pub struct MorphisSignature {
    file_signature: MIDIFileUniqueSignature,
    note_count: u64,
    block_note_counts: Vec<u32>,
}

impl MorphisMIDIFile {
    pub fn load_from_file(
        path: impl Into<PathBuf>,
        player: Arc<WasabiAudioPlayer>,
        settings: &MidiSettings,
    ) -> Result<Self, WasabiError> {
        let ticks_per_second = 10000;

        let (file, signature) = open_file_and_signature(path)?;
        let midi = TKMIDIFile::open_from_stream(file, None).map_err(WasabiError::MidiLoadError)?;

        let ppq = midi.ppq();
        let merged = pipe!(
            midi.iter_all_track_events_merged_batches()
            |>TimeCaster::<f64>::cast_event_delta()
            |>cancel_tempo_events(250000)
            |>scale_event_time(1.0 / ppq as f64)
            |>unwrap_items()
        );

        let colors = MIDIColor::new_vec_from_settings(midi.track_count(), settings)?;

        type Ev = Delta<f64, Track<EventBatch<Event>>>;
        let (key_snd, key_rcv) = crossbeam_channel::bounded::<Arc<Ev>>(1000);
        let (audio_snd, audio_rcv) = crossbeam_channel::bounded::<Arc<Ev>>(1000);

        let key_join_handle = thread::spawn(move || {
            // 256 keys, each with a vec of (start, end, color)
            let mut notes: Vec<Vec<(i32, i32, i32)>> = vec![Vec::new(); 256];
            // Track active notes: key -> channel_track -> (start_time, color)
            let mut active: Vec<Vec<Option<(i32, i32)>>> = vec![vec![None; 4096]; 256];

            let mut time = 0.0;
            let mut note_count = 0u64;

            for batch in key_rcv.into_iter() {
                time += batch.delta;
                let int_time = (time * ticks_per_second as f64) as i32;

                fn channel_track(channel: u8, track: u32) -> usize {
                    (channel as usize) + (track as usize) * 16
                }

                for event in batch.iter_events() {
                    let track = event.track;
                    match event.as_event() {
                        Event::NoteOn(e) => {
                            let ct = channel_track(e.channel, track);
                            let color = colors[ct].as_u32() as i32;
                            active[e.key as usize][ct] = Some((int_time, color));
                            note_count += 1;
                        }
                        Event::NoteOff(e) => {
                            let ct = channel_track(e.channel, track);
                            if let Some((start, color)) = active[e.key as usize][ct].take() {
                                notes[e.key as usize].push((start, int_time, color));
                            }
                        }
                        _ => {}
                    }
                }
            }

            let final_time = (time * ticks_per_second as f64) as i32;

            // End any remaining active notes
            for (key_idx, key_notes) in active.iter_mut().enumerate() {
                for slot in key_notes {
                    if let Some((start, color)) = slot.take() {
                        notes[key_idx].push((start, final_time, color));
                    }
                }
            }

            // Build blocks: sort notes by start time
            let blocks: Vec<MorphisBlock> = notes
                .into_iter()
                .map(|mut key_notes| {
                    key_notes.sort_by_key(|n| n.0);
                    MorphisBlock {
                        start_time: 0,
                        end_time: final_time as u32,
                        notes: key_notes
                            .into_iter()
                            .map(|(s, e, c)| blocks::MorphisNoteGpu {
                                start_time: s,
                                end_time: e,
                                color: c,
                            })
                            .collect(),
                    }
                })
                .collect();

            (blocks, note_count)
        });

        let audio_join_handle = thread::spawn(|| {
            let vec: Vec<_> = CompressedAudio::build_blocks(audio_rcv.into_iter()).collect();
            vec
        });

        let mut length = 0.0;
        for batch in merged {
            length += batch.delta;
            let batch = Arc::new(batch);
            key_snd.send(batch.clone()).unwrap();
            audio_snd.send(batch).unwrap();
        }
        drop(key_snd);
        drop(audio_snd);

        let (blocks, note_count) = key_join_handle.join().unwrap();
        let audio = audio_join_handle.join().unwrap();

        let mut timer = TimeKeeper::new(settings.start_delay);
        InRamAudioPlayer::new(audio, timer.get_listener(), player).spawn_playback();

        Ok(MorphisMIDIFile {
            blocks,
            timer,
            length,
            note_count,
            ticks_per_second,
            signature,
        })
    }

    pub fn key_blocks(&self) -> &[MorphisBlock] {
        &self.blocks
    }

    pub fn ticks_per_second(&self) -> u32 {
        self.ticks_per_second
    }

    pub fn current_time(&self) -> Duration {
        self.timer.get_time()
    }

    pub fn morphis_signature(&self) -> MorphisSignature {
        MorphisSignature {
            file_signature: self.signature.clone(),
            note_count: self.note_count,
            block_note_counts: self.blocks.iter().map(|b| b.notes.len() as u32).collect(),
        }
    }
}

impl MIDIFileBase for MorphisMIDIFile {
    fn midi_length(&self) -> Option<f64> {
        Some(self.length)
    }

    fn parsed_up_to(&self) -> Option<f64> {
        None
    }

    fn timer(&self) -> &TimeKeeper {
        &self.timer
    }

    fn timer_mut(&mut self) -> &mut TimeKeeper {
        &mut self.timer
    }

    fn allows_seeking_backward(&self) -> bool {
        true
    }

    fn stats(&self) -> MIDIFileStats {
        let time = self.timer.get_time().as_seconds_f64();
        let time_int = (time * self.ticks_per_second as f64) as i32;

        let passed_notes = self
            .key_blocks()
            .iter()
            .map(|b| b.get_notes_passed_at(time_int) as u64)
            .sum();

        MIDIFileStats {
            total_notes: Some(self.note_count),
            passed_notes: Some(passed_notes),
        }
    }

    fn signature(&self) -> &MIDIFileUniqueSignature {
        &self.signature
    }
}
