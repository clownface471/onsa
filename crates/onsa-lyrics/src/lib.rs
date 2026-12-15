//! Onsa lyrics.
//!
//! Owns the LRC format, the lyrics that come from files (a `.lrc` beside the
//! song, or the words kept inside the song's own tags) and the shape of what
//! LRCLIB is asked and answers (SPEC §10).
//!
//! What this crate does not own is the network and the database. The one
//! HTTP client belongs to the application (SPEC §1) and the cache belongs to
//! the library, so what is here builds a question and reads an answer while
//! somebody else carries it. That keeps this crate free of the other Onsa
//! crates, as SPEC §2 asks.

#![warn(missing_docs)]

pub mod beside;
pub mod lrc;
pub mod lrclib;
pub mod vtt;

use std::collections::HashMap;

use thiserror::Error;

/// Result alias for lyrics operations.
pub type Result<T> = std::result::Result<T, Error>;

/// Anything the lyrics module can fail at.
///
/// Reading lyrics is not one of them: a file Onsa cannot make sense of is
/// lyrics it does not have, which is an ordinary thing rather than a
/// failure. What can fail is writing, and only writing.
#[derive(Debug, Error)]
pub enum Error {
    /// A lyrics file could not be read or written.
    #[error("lyrics i/o failed: {0}")]
    Io(#[from] std::io::Error),
    /// A remote lyrics source answered with something unusable.
    #[error("lyrics source failed: {0}")]
    Source(String),
}

/// One word, and when it is sung.
///
/// Only files with per-word timing carry these (SPEC §10); most do not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    /// When it begins, in milliseconds from the start of the song.
    pub at_ms: i64,
    /// The word, with whatever spacing followed it in the file.
    pub text: String,
}

/// One line of lyrics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// When it is sung, or `None` for a line the file gave no time.
    pub at_ms: Option<i64>,
    /// The words, as one string, markers taken out.
    pub text: String,
    /// The words on their own, when the file timed them one by one.
    pub words: Vec<Word>,
}

impl Line {
    /// A line with a time and nothing else about it.
    pub fn at(at_ms: i64, text: impl Into<String>) -> Self {
        Self {
            at_ms: Some(at_ms),
            text: text.into(),
            words: Vec::new(),
        }
    }

    /// A line the file gave no time.
    pub fn untimed(text: impl Into<String>) -> Self {
        Self {
            at_ms: None,
            text: text.into(),
            words: Vec::new(),
        }
    }
}

/// A song's words, in the order they are shown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lyrics {
    /// The lines. Timed ones are in time order; a line without a time keeps
    /// its place among the ones it was written between.
    pub lines: Vec<Line>,
    /// What the file's own `[offset:]` asked for, in milliseconds.
    ///
    /// It is already in [`Line::at_ms`]; this is kept so the value can be
    /// shown and tested, not so it can be applied again.
    pub offset_ms: i64,
}

impl Lyrics {
    /// Whether the words are timed, and can follow the song.
    pub fn synced(&self) -> bool {
        self.lines.iter().any(|line| line.at_ms.is_some())
    }

    /// Whether there is nothing to show.
    pub fn is_empty(&self) -> bool {
        self.lines.iter().all(|line| line.text.trim().is_empty())
    }

    /// Which line belongs to a moment, counting an offset the listener set.
    ///
    /// A positive offset moves the words later, which is what a listener who
    /// feels the lyrics arrive too early reaches for. Before the first line
    /// there is no answer.
    pub fn line_at(&self, at_ms: i64, offset_ms: i64) -> Option<usize> {
        let want = at_ms - offset_ms;
        let mut found = None;
        for (index, line) in self.lines.iter().enumerate() {
            match line.at_ms {
                Some(time) if time <= want => found = Some(index),
                Some(_) => break,
                None => {}
            }
        }
        found
    }

    /// The lyrics as they are shown: invisible marks taken out of the text,
    /// and a line written many times over for karaoke kept once, at its
    /// first time.
    ///
    /// Lines are compared by [`comparable`] text. A file YouTube's karaoke
    /// captions became ([`Lyrics::youtube_karaoke`]) writes each line again
    /// every few tenths of a second as the colour moves, sometimes taking
    /// turns with another line (A, B, A, B): there a line that comes back
    /// within [`KARAOKE_GAP_MS`] of its last appearance is the same line,
    /// whatever came in between. Any other file only loses a line that
    /// follows itself sooner than it could be sung ([`shortest_sung_ms`]),
    /// so a chorus that really is sung again stays.
    ///
    /// For showing and for new files only: what a listener's own file says
    /// is never rewritten with this.
    pub fn for_showing(mut self) -> Self {
        let karaoke = self.youtube_karaoke();
        let mut kept: Vec<Line> = Vec::with_capacity(self.lines.len());
        // Karaoke: when each line last appeared, merged copies included.
        let mut seen: HashMap<String, i64> = HashMap::new();
        // Otherwise: the last kept line, and when the line before this one was.
        let mut last_key = String::new();
        let mut last_seen: Option<i64> = None;
        for mut line in self.lines {
            let key = comparable(&line.text);
            let doubled = match line.at_ms {
                Some(at) if !key.is_empty() && karaoke => seen
                    .insert(key.clone(), at)
                    .is_some_and(|before| at - before < KARAOKE_GAP_MS),
                Some(at) if !key.is_empty() => {
                    !kept.is_empty()
                        && key == last_key
                        && last_seen.is_some_and(|seen| at - seen < shortest_sung_ms(&key))
                }
                _ => false,
            };
            last_seen = line.at_ms;
            if doubled {
                continue;
            }
            line.text = shown(&line.text).trim().to_string();
            for word in &mut line.words {
                word.text = shown(&word.text);
            }
            last_key = key;
            kept.push(line);
        }
        self.lines = kept;
        self
    }

    /// Whether these lines came from YouTube's karaoke captions: most of
    /// them are wrapped in zero-width spaces (U+200B), which the captions
    /// also move through the line to mark how far the singing has got.
    pub fn youtube_karaoke(&self) -> bool {
        let (wrapped, total) = self
            .lines
            .iter()
            .filter(|line| line.at_ms.is_some() && !comparable(&line.text).is_empty())
            .fold((0usize, 0usize), |(wrapped, total), line| {
                let both = line.text.starts_with(ZERO_WIDTH_SPACE)
                    && line.text.ends_with(ZERO_WIDTH_SPACE);
                (wrapped + usize::from(both), total + 1)
            });
        wrapped * 2 > total
    }

    /// The words as plain text, which is how untimed lyrics are shown.
    pub fn plain(&self) -> String {
        self.lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// How far apart, at most, two appearances of one line in a karaoke file
/// are taken for the same singing of it.
pub const KARAOKE_GAP_MS: i64 = 4_000;

const ZERO_WIDTH_SPACE: char = '\u{200b}';

/// Marks that take no room on screen: zero-width space, non-joiner and
/// joiner, word joiner, and the byte order mark.
const INVISIBLE: [char; 5] = ['\u{200b}', '\u{200c}', '\u{200d}', '\u{2060}', '\u{feff}'];

/// The invisible marks taken out before a line is shown. The joiners stay:
/// some scripts and emoji need them to draw right.
const NOT_SHOWN: [char; 3] = ['\u{200b}', '\u{2060}', '\u{feff}'];

/// A line's words as they are compared: no invisible marks, and spaces
/// tidied to one between words.
pub fn comparable(text: &str) -> String {
    text.chars()
        .filter(|ch| !INVISIBLE.contains(ch))
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A line's words without the marks that only get in the way on screen.
fn shown(text: &str) -> String {
    text.chars().filter(|ch| !NOT_SHOWN.contains(ch)).collect()
}

/// The least time anyone could sing `text` in: a tenth of a second for
/// each syllable, which is faster than the fastest rap. A Japanese kana is
/// one mora (a small one, `ゃ` or `っ`, none), a kanji two, a Hangul block
/// one; in an alphabet, each run of vowels in a word is one syllable, and a
/// word with none is one.
pub fn shortest_sung_ms(text: &str) -> i64 {
    const SMALL: &str = "ぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮ";
    const VOWELS: &str = "aeiouyàáâãäåèéêëìíîïòóôõöùúûüýÿ";
    let mut syllables = 0i64;
    for word in text.split_whitespace() {
        let mut in_vowels = false;
        let mut letters = false;
        let mut runs = 0i64;
        for ch in word.chars() {
            let code = ch as u32;
            if (0x3040..=0x30ff).contains(&code) {
                syllables += i64::from(!SMALL.contains(ch));
                in_vowels = false;
            } else if (0x4e00..=0x9fff).contains(&code) || (0x3400..=0x4dbf).contains(&code) {
                syllables += 2;
                in_vowels = false;
            } else if (0xac00..=0xd7af).contains(&code) {
                syllables += 1;
                in_vowels = false;
            } else if ch.is_alphanumeric() {
                letters = true;
                let vowel = ch.to_lowercase().all(|low| VOWELS.contains(low));
                if vowel && !in_vowels {
                    runs += 1;
                }
                in_vowels = vowel;
            } else {
                in_vowels = false;
            }
        }
        if letters {
            syllables += runs.max(1);
        }
    }
    syllables * 100
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timed(lines: &[(i64, &str)]) -> Lyrics {
        Lyrics {
            lines: lines
                .iter()
                .map(|(at, text)| Line::at(*at, *text))
                .collect(),
            offset_ms: 0,
        }
    }

    #[test]
    fn a_karaoke_line_written_many_times_is_one_line() {
        let lyrics = timed(&[
            (90_000, "もう一度だけ君の名前を呼ぶよ"),
            (94_000, "Alice in my wonderland tonight"),
            (94_400, "Alice in my wonderland tonight"),
            (94_850, "Alice in my wonderland tonight"),
            (95_300, "Alice in my wonderland tonight"),
            (97_000, "もう一度だけ君の名前を呼ぶよ"),
            (97_350, "もう一度だけ君の名前を呼ぶよ"),
        ]);
        assert_eq!(
            lyrics.for_showing().lines,
            vec![
                Line::at(90_000, "もう一度だけ君の名前を呼ぶよ"),
                Line::at(94_000, "Alice in my wonderland tonight"),
                Line::at(97_000, "もう一度だけ君の名前を呼ぶよ"),
            ],
            "each kept once, at its first time"
        );
    }

    #[test]
    fn a_line_that_is_really_sung_again_stays() {
        // A chorus sung twice, and short lines repeated quickly on purpose,
        // as songs really do (these gaps are from real lyrics files).
        let lyrics = timed(&[
            (60_000, "Take me back to the place where we started"),
            (64_500, "Take me back to the place where we started"),
            (70_000, "You have left"),
            (70_590, "You have left"),
            (71_500, "Blast away"),
            (72_220, "Blast away"),
            (73_000, "Fix fix"),
            (74_130, "Fix fix"),
            // A note has no syllables to sing: never taken for a double.
            (80_000, "♪"),
            (80_100, "♪"),
        ]);
        assert_eq!(lyrics.clone().for_showing(), lyrics, "every one stays");
    }

    #[test]
    fn ordinary_lyrics_are_left_as_they_are() {
        let mut lyrics = timed(&[
            (1_000, "最低の評価でも"),
            (3_000, "赤点の答案"),
            (5_000, ""),
            (5_100, ""),
            (6_000, "and then"),
        ]);
        lyrics.lines.insert(2, Line::untimed("[Chorus]"));
        lyrics.offset_ms = 250;
        assert_eq!(lyrics.clone().for_showing(), lyrics);
    }

    /// A made-up line the way YouTube's karaoke captions write it: wrapped
    /// in zero-width spaces, with one more inside it at `mark` (a byte
    /// index into `text`) to show how far the singing has got.
    fn sung(text: &str, mark: Option<usize>) -> String {
        let inner = match mark {
            Some(at) => format!("{}\u{200b}{}", &text[..at], &text[at..]),
            None => text.to_string(),
        };
        format!("\u{200b}\u{200b}\u{200b} \u{200b}{inner}\u{200b} \u{200b}\u{200b}")
    }

    #[test]
    fn karaoke_captions_with_moving_marks_are_one_line_each() {
        let lantern = "Lanterns drift along the river";
        let paper = "Paper boats are sailing home";
        let lyrics = timed(&[
            (10_000, &sung(lantern, None)),
            (10_300, &sung(lantern, Some(9))),
            // Two lines taking turns, as in a duet: A, B, A, B.
            (10_600, &sung(paper, None)),
            (10_900, &sung(lantern, Some(15))),
            (11_200, &sung(paper, Some(6))),
            (11_500, &sung(lantern, Some(22))),
            (11_800, &sung(paper, Some(12))),
        ]);
        assert!(lyrics.youtube_karaoke());
        assert_eq!(
            lyrics.for_showing().lines,
            vec![Line::at(10_000, lantern), Line::at(10_600, paper)],
            "each once, at its first time, with nothing invisible left"
        );
    }

    #[test]
    fn a_karaoke_chorus_sung_again_later_stays() {
        let chorus = "Hold the light until the morning";
        let lyrics = timed(&[
            (20_000, &sung(chorus, None)),
            (20_400, &sung(chorus, Some(5))),
            (21_000, &sung(chorus, Some(14))),
            (30_000, &sung("Then the quiet falls", None)),
            // Four seconds or more after it was last up: sung again.
            (35_000, &sung(chorus, None)),
            (35_400, &sung(chorus, Some(5))),
        ]);
        assert_eq!(
            lyrics.for_showing().lines,
            vec![
                Line::at(20_000, chorus),
                Line::at(30_000, "Then the quiet falls"),
                Line::at(35_000, chorus),
            ]
        );
    }

    #[test]
    fn a_line_and_its_translation_keep_their_shared_time() {
        let lyrics = timed(&[
            (5_000, &sung("Hoshi ga furu yoru ni", None)),
            (5_000, &sung("On a night of falling stars", None)),
            (5_300, &sung("Hoshi ga furu yoru ni", Some(5))),
        ]);
        assert_eq!(
            lyrics.for_showing().lines,
            vec![
                Line::at(5_000, "Hoshi ga furu yoru ni"),
                Line::at(5_000, "On a night of falling stars"),
            ]
        );
    }

    #[test]
    fn a_file_that_is_not_karaoke_keeps_the_syllable_rule() {
        // One stray zero-width space does not make a karaoke file: the
        // repeat a second later is sung again, and stays.
        let lyrics = timed(&[
            (1_000, "Come\u{200b} home"),
            (2_000, "Come home"),
            (2_100, "Come home"),
            (4_000, "Goodbye"),
        ]);
        assert!(!lyrics.youtube_karaoke());
        assert_eq!(
            lyrics.for_showing().lines,
            vec![
                Line::at(1_000, "Come home"),
                Line::at(2_000, "Come home"),
                Line::at(4_000, "Goodbye"),
            ]
        );
    }

    #[test]
    fn lines_are_compared_without_what_cannot_be_seen() {
        assert_eq!(
            comparable("\u{feff}\u{200b} hi\u{200b}rumu  \u{2060}su\u{200c}kima\u{200d} "),
            "hirumu sukima"
        );
        assert_eq!(
            shown("a\u{200d}b\u{200b}c\u{2060}d\u{200c}e\u{feff}"),
            "a\u{200d}bcd\u{200c}e"
        );
    }

    #[test]
    fn syllables_are_counted_the_way_they_are_sung() {
        assert_eq!(shortest_sung_ms("You have left"), 400);
        assert_eq!(shortest_sung_ms("Blast away"), 300);
        assert_eq!(
            shortest_sung_ms("きょう"),
            200,
            "small kana is no mora of its own"
        );
        assert_eq!(shortest_sung_ms("名前"), 400);
        assert_eq!(shortest_sung_ms("사랑해"), 300);
        assert_eq!(shortest_sung_ms("♪"), 0);
    }

    fn three() -> Lyrics {
        Lyrics {
            lines: vec![
                Line::at(1_000, "satu"),
                Line::at(2_000, "dua"),
                Line::at(3_000, "tiga"),
            ],
            offset_ms: 0,
        }
    }

    #[test]
    fn the_line_before_a_moment_is_the_one_being_sung() {
        let lyrics = three();
        assert_eq!(lyrics.line_at(0, 0), None);
        assert_eq!(lyrics.line_at(1_000, 0), Some(0));
        assert_eq!(lyrics.line_at(2_500, 0), Some(1));
        assert_eq!(lyrics.line_at(90_000, 0), Some(2));
    }

    #[test]
    fn a_positive_offset_holds_the_words_back() {
        let lyrics = three();
        // With the words half a second late, the second line has not
        // arrived yet at two seconds.
        assert_eq!(lyrics.line_at(2_000, 500), Some(0));
        assert_eq!(lyrics.line_at(2_500, 500), Some(1));
        // And a negative one brings them forward.
        assert_eq!(lyrics.line_at(1_800, -500), Some(1));
    }

    #[test]
    fn an_untimed_line_is_never_the_one_being_sung() {
        let lyrics = Lyrics {
            lines: vec![
                Line::at(1_000, "satu"),
                Line::untimed("(instrumental)"),
                Line::at(3_000, "tiga"),
            ],
            offset_ms: 0,
        };
        assert_eq!(lyrics.line_at(2_000, 0), Some(0));
        assert_eq!(lyrics.line_at(3_500, 0), Some(2));
        assert!(lyrics.synced());
    }

    #[test]
    fn lyrics_without_a_single_time_are_plain_text() {
        let lyrics = Lyrics {
            lines: vec![Line::untimed("satu"), Line::untimed("dua")],
            offset_ms: 0,
        };
        assert!(!lyrics.synced());
        assert_eq!(lyrics.plain(), "satu\ndua");
        assert_eq!(lyrics.line_at(5_000, 0), None);
    }
}
