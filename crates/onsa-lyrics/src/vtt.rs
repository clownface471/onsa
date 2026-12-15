//! Subtitles as lyrics: a WebVTT file, as YouTube serves an uploader's own
//! captions, read into timed lines.
//!
//! Each cue becomes one line at the time it starts. Only a cue's first line
//! is kept: a second line is usually a reading or a translation of the
//! first (`最低の評価でも` / `saitei no hyouka demo`).

use crate::{Line, Lyrics};

/// The lines of a WebVTT file. Nothing timed comes back as empty lyrics.
pub fn parse(text: &str) -> Lyrics {
    let mut lines: Vec<Line> = Vec::new();
    let mut rows = text.lines().map(str::trim);
    while let Some(row) = rows.next() {
        let Some((start, _)) = row.split_once("-->") else {
            continue;
        };
        let Some(at_ms) = timestamp(start.trim()) else {
            continue;
        };
        let first = rows.next().map(clean).unwrap_or_default();
        if first.is_empty() {
            continue;
        }
        // A caption that stays up while the next one is typed repeats.
        if lines
            .last()
            .is_some_and(|last| crate::comparable(&last.text) == crate::comparable(&first))
        {
            continue;
        }
        lines.push(Line::at(at_ms, first));
    }
    lines.sort_by_key(|line| line.at_ms);
    // Karaoke captions put the same line up again and again, not always
    // next to each other in the file; in time order they are.
    Lyrics {
        lines,
        offset_ms: 0,
    }
    .for_showing()
}

/// `hh:mm:ss.mmm` or `mm:ss.mmm`, in milliseconds.
fn timestamp(text: &str) -> Option<i64> {
    let (clock, millis) = text.split_once('.')?;
    let millis: i64 = millis.get(..3)?.parse().ok()?;
    let mut seconds = 0i64;
    for part in clock.split(':') {
        seconds = seconds * 60 + part.parse::<i64>().ok()?;
    }
    Some(seconds * 1_000 + millis)
}

/// A caption line without its markup (`<c>`, `<i>`, inline times) and with
/// the common entities read.
fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_tag = false;
    for ch in text.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_cue_is_its_first_line_at_its_start() {
        let vtt = "WEBVTT\nKind: captions\nLanguage: ja\n\n\
            00:00:25.685 --> 00:00:27.400\n最低の評価でも\nsaitei no hyouka demo\n\n\
            00:00:27.420 --> 00:00:28.880\n<c>赤点の</c>答案 &amp; 君\n\n\
            00:00:28.880 --> 00:00:29.000\n<c>赤点の</c>答案 &amp; 君\n\n\
            01:02:03.040 --> 01:02:05.000\n\n";
        let lyrics = parse(vtt);
        assert_eq!(
            lyrics.lines,
            vec![
                Line::at(25_685, "最低の評価でも"),
                Line::at(27_420, "赤点の答案 & 君"),
            ]
        );
        assert_eq!(
            crate::lrc::write(&lyrics),
            "[00:25.68]最低の評価でも\n[00:27.42]赤点の答案 & 君\n"
        );
        assert_eq!(timestamp("01:02:03.040"), Some(3_723_040));
        assert_eq!(timestamp("02:03.040"), Some(123_040));
        assert!(parse("WEBVTT\n\n").is_empty());
    }

    #[test]
    fn karaoke_captions_become_one_line_each() {
        // The coloured part moves word by word; the cues for one line are
        // interleaved with the next line's, so they do not touch in the file.
        let vtt = "WEBVTT\n\n\
            00:01:34.000 --> 00:01:34.400\n<c.c1>Alice</c> in my wonderland tonight\n\n\
            00:01:37.000 --> 00:01:37.400\n<c.c1>Run</c> away with me\n\n\
            00:01:34.400 --> 00:01:34.800\n<c.c1>Alice in</c> my wonderland tonight\n\n\
            00:01:37.400 --> 00:01:37.800\n<c.c1>Run away</c> with me\n\n\
            00:01:34.800 --> 00:01:35.300\n<c.c1>Alice in my</c> wonderland tonight\n\n";
        assert_eq!(
            parse(vtt).lines,
            vec![
                Line::at(94_000, "Alice in my wonderland tonight"),
                Line::at(97_000, "Run away with me"),
            ]
        );
    }

    #[test]
    fn karaoke_captions_marked_with_zero_width_spaces_become_one_line_each() {
        let z = '\u{200b}';
        let cue = |at: &str, text: &str| format!("{at} --> 00:00:09.000\n{z}{z} {text}{z} {z}\n\n");
        let vtt = format!(
            "WEBVTT\n\n{}{}{}{}",
            cue("00:00:01.000", "Paper boats"),
            cue("00:00:01.300", &format!("Pa{z}per boats")),
            cue("00:00:01.600", "Lanterns drift"),
            cue("00:00:01.900", &format!("Paper {z}boats")),
        );
        let lyrics = parse(&vtt);
        assert_eq!(
            lyrics.lines,
            vec![
                Line::at(1_000, "Paper boats"),
                Line::at(1_600, "Lanterns drift")
            ]
        );
        assert_eq!(
            crate::lrc::write(&lyrics),
            "[00:01.00]Paper boats\n[00:01.60]Lanterns drift\n",
            "a new file keeps no invisible marks"
        );
    }
}
