// //// Neoffice — added file (no upstream equivalent): when the microphone stops by itself.

//! What a dictation hears of the voice, and when it stops by itself. Neoffice has one microphone, with the same numbers wherever
//! one dictates (its design system, « Dictation: one microphone »; `testdata/dictation.contract.json` has them for the tests):
//! three seconds of silence after the voice end the recording, eight seconds without a word let the microphone go, and three
//! minutes are the longest. The voice is what rises over the room's noise, read in the first 300 ms.
//!
//! Silence is counted from what was listened to, never from the clock: an app that drew nothing for a while heard nothing of what
//! was said meanwhile, and must not cut someone who is speaking.

/// The silence that ends a recording, once the person has spoken.
pub(crate) const SILENCE_MS: f64 = 3_000.0;
/// Without a word for that long from the start, the microphone is let go and nothing is written.
pub(crate) const NO_VOICE_MS: f64 = 8_000.0;
/// The longest recording.
pub(crate) const MAX_MS: f64 = 180_000.0;
/// From here on the running time warns that the end comes.
pub(crate) const WARN_AT_MS: f64 = 165_000.0;
/// The room is listened to that long before anything counts as a voice.
const NOISE_WINDOW_MS: f64 = 300.0;
/// How often the voice's level is read.
const LEVEL_EVERY_MS: f64 = 60.0;

/// A level under this one is no voice, however quiet the room (root mean square of the samples, 0 to 1).
const VOICE_MIN: f32 = 0.012;
/// The voice stands this many times over the room's noise.
const VOICE_OVER_NOISE: f32 = 3.0;
/// The highest level asked of a voice. Someone who speaks as soon as they click is read as the room's noise: asked for three times
/// that, their voice would count as silence. In a room louder than this nothing cuts, and the person stops it.
const VOICE_ASKED_AT_MOST: f32 = 0.05;
/// What empties before the cut shows once the quiet has lasted this long.
const RING_AFTER_MS: f64 = 400.0;
/// The most time one reading stands for: past it, nobody listened.
const HEARD_AT_ONCE_MS: f64 = 250.0;

/// Why a recording ended without the person stopping it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cut {
    /// Three seconds of silence after the voice: what was said is written down.
    Silence,
    /// Eight seconds without a word: nothing is.
    NoVoice,
    /// The longest recording: what was said is written down.
    TooLong,
}

/// What was heard since the recording began. The times are in milliseconds from its start.
#[derive(Debug, Clone, Default)]
pub(crate) struct Ear {
    /// The readings of the room: their sum, and how many.
    noise: (f32, u32),
    /// The level from which it is a voice, once the room was heard.
    threshold: Option<f32>,
    read_at: Option<f64>,
    /// A voice was heard.
    spoke: bool,
    /// The quiet since the last voice (or since the start), as listened to.
    quiet: f64,
    level: f32,
}

impl Ear {
    /// Whether it is time to read the level again.
    pub(crate) fn due(&self, at: f64) -> bool {
        self.read_at.is_none_or(|last| at - last >= LEVEL_EVERY_MS)
    }

    /// The level read at `at`: whether the recording ends there.
    pub(crate) fn hear(&mut self, at: f64, rms: f32) -> Option<Cut> {
        let since_last = (at - self.read_at.unwrap_or(0.0)).clamp(0.0, HEARD_AT_ONCE_MS);
        self.read_at = Some(at);
        if at < NOISE_WINDOW_MS {
            self.noise.0 += rms;
            self.noise.1 += 1;
            self.quiet += since_last;
            return None;
        }
        let threshold = *self.threshold.get_or_insert_with(|| {
            let noise = if self.noise.1 == 0 { 0.0 } else { self.noise.0 / self.noise.1 as f32 };
            (noise * VOICE_OVER_NOISE).clamp(VOICE_MIN, VOICE_ASKED_AT_MOST)
        });
        self.level = (rms / (threshold * 4.0)).clamp(0.0, 1.0);
        if rms >= threshold {
            self.spoke = true;
            self.quiet = 0.0;
            return None;
        }
        self.quiet += since_last;
        match self.spoke {
            true if self.quiet >= SILENCE_MS => Some(Cut::Silence),
            false if self.quiet >= NO_VOICE_MS => Some(Cut::NoVoice),
            _ => None,
        }
    }

    /// The voice's level, from 0 to 1, for the bars that follow it.
    pub(crate) fn level(&self) -> f32 {
        self.level
    }

    /// What is left of the silence before the cut, from 1 to 0; `None` while the person speaks, or has not spoken yet.
    pub(crate) fn left(&self) -> Option<f32> {
        (self.spoke && self.quiet >= RING_AFTER_MS).then(|| (1.0 - self.quiet / SILENCE_MS).clamp(0.0, 1.0) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: f32 = 0.002;
    const VOICE: f32 = 0.08;

    /// Reads `level` every 80 ms (the frames of a pane that listens) from `from` to `to`: the cut, and when it came.
    fn hear(ear: &mut Ear, from: f64, to: f64, level: f32) -> Option<(Cut, f64)> {
        let mut at = from;
        while at < to {
            if ear.due(at)
                && let Some(cut) = ear.hear(at, level)
            {
                return Some((cut, at));
            }
            at += 80.0;
        }
        None
    }

    #[test]
    fn its_numbers_are_the_ones_of_the_one_microphone() {
        let contract: serde_json::Value = serde_json::from_str(include_str!("../testdata/dictation.contract.json")).unwrap();
        for (key, here) in [
            ("silence_ms", SILENCE_MS),
            ("no_voice_ms", NO_VOICE_MS),
            ("max_ms", MAX_MS),
            ("warn_at_ms", WARN_AT_MS),
            ("noise_window_ms", NOISE_WINDOW_MS),
            ("level_every_ms", LEVEL_EVERY_MS),
        ] {
            assert_eq!(contract["cut"][key].as_f64(), Some(here), "{key}");
        }
    }

    #[test]
    fn three_seconds_of_silence_after_the_voice_end_it_and_a_pause_to_think_does_not() {
        let mut ear = Ear::default();
        assert_eq!(hear(&mut ear, 0.0, 900.0, ROOM), None, "the room, before the first word");
        assert_eq!(hear(&mut ear, 900.0, 3_000.0, VOICE), None);
        assert_eq!(hear(&mut ear, 3_000.0, 5_000.0, ROOM), None, "two seconds to think");
        assert_eq!(hear(&mut ear, 5_000.0, 6_000.0, VOICE), None);
        let (cut, at) = hear(&mut ear, 6_000.0, 20_000.0, ROOM).unwrap();
        assert_eq!(cut, Cut::Silence);
        assert!((8_900.0..9_200.0).contains(&at), "cut at {at}");
    }

    #[test]
    fn eight_seconds_without_a_word_let_the_microphone_go() {
        let mut ear = Ear::default();
        let (cut, at) = hear(&mut ear, 0.0, 20_000.0, ROOM).unwrap();
        assert_eq!(cut, Cut::NoVoice);
        assert!((7_900.0..8_200.0).contains(&at), "let go at {at}");
    }

    #[test]
    fn a_noisy_room_is_not_a_voice() {
        // A fan at 0.01: over a quiet room's threshold once it swells, not over this room's.
        let mut ear = Ear::default();
        hear(&mut ear, 0.0, 300.0, 0.01);
        assert_eq!(hear(&mut ear, 300.0, 2_000.0, VOICE), None);
        assert_eq!(hear(&mut ear, 2_000.0, 9_000.0, 0.02).map(|(cut, _)| cut), Some(Cut::Silence));
    }

    /// Someone who speaks as they click is read as the room's noise: their voice still counts.
    #[test]
    fn someone_who_speaks_at_once_is_heard() {
        let mut ear = Ear::default();
        assert_eq!(hear(&mut ear, 0.0, 12_000.0, VOICE), None, "their voice was taken for the room's noise");
        assert_eq!(hear(&mut ear, 12_000.0, 20_000.0, ROOM).map(|(cut, _)| cut), Some(Cut::Silence));
    }

    /// The app drew nothing for five seconds (it was busy): it heard nothing, which is no silence.
    #[test]
    fn a_moment_when_nobody_listened_is_no_silence() {
        let mut ear = Ear::default();
        hear(&mut ear, 0.0, 300.0, ROOM);
        hear(&mut ear, 300.0, 2_000.0, VOICE);
        assert_eq!(ear.hear(7_000.0, ROOM), None);
        assert_eq!(hear(&mut ear, 7_080.0, 9_000.0, ROOM), None);
        assert_eq!(hear(&mut ear, 9_000.0, 12_000.0, ROOM).map(|(cut, _)| cut), Some(Cut::Silence));
    }

    #[test]
    fn what_is_left_before_the_cut_shows_in_a_silence_only() {
        let mut ear = Ear::default();
        hear(&mut ear, 0.0, 300.0, ROOM);
        assert_eq!(hear(&mut ear, 300.0, 2_000.0, ROOM), None);
        assert_eq!(ear.left(), None, "nothing said yet: nothing to cut");
        hear(&mut ear, 2_000.0, 3_000.0, VOICE);
        assert!(ear.left().is_none() && ear.level() > 0.9);
        hear(&mut ear, 3_000.0, 3_300.0, ROOM);
        assert_eq!(ear.left(), None, "between two words");
        hear(&mut ear, 3_300.0, 4_600.0, ROOM);
        assert!(ear.left().is_some_and(|left| (0.4..0.6).contains(&left)), "{:?}", ear.left());
        hear(&mut ear, 4_600.0, 4_700.0, VOICE);
        assert_eq!(ear.left(), None);
    }
}
