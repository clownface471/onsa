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

    /// The same lyrics without lines that come back too soon to have been
    /// sung again: karaoke captions write one line many times while the
    /// colour moves across it, and turned into lines they repeat a few
    /// tenths of a second apart. A line that comes back sooner after its
    /// last appearance than the whole of it could be sung
    /// ([`shortest_sung_ms`]) is the same line, kept once at its first
    /// time. A chorus that really is sung twice is further apart than that,
    /// and stays.
    ///
    /// For showing and for new files only: what a listener's own file says
    /// is never rewritten with this.
    pub fn without_doubles(mut self) -> Self {
        let mut kept: Vec<Line> = Vec::with_capacity(self.lines.len());
        // When the last kept line last appeared, merged copies included.
        let mut last_seen: Option<i64> = None;
        for line in self.lines {
            let doubled = match (kept.last(), line.at_ms, last_seen) {
                (Some(last), Some(at), Some(seen)) => {
                    !line.text.trim().is_empty()
                        && last.text == line.text
                        && at - seen < shortest_sung_ms(&line.text)
                }
                _ => false,
            };
            last_seen = line.at_ms;
            if !doubled {
                kept.push(line);
            }
        }
        self.lines = kept;
        self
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
            lyrics.without_doubles().lines,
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
        assert_eq!(lyrics.clone().without_doubles(), lyrics, "every one stays");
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
        assert_eq!(lyrics.clone().without_doubles(), lyrics);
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
