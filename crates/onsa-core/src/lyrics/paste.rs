//! Words the listener brings themselves (SPEC M17): pasted text tidied, and
//! plain lines given their times by tapping along with the song.
//!
//! Nothing here reads a web page. The text is whatever the listener pasted,
//! and what is taken out of it is what lyrics sites put around the words:
//! section labels, contributor counts, "you might also like", links.

/// What a section label may say, lower case, before any number.
const SECTIONS: &[&str] = &[
    "verse",
    "chorus",
    "pre-chorus",
    "prechorus",
    "post-chorus",
    "bridge",
    "intro",
    "outro",
    "hook",
    "refrain",
    "interlude",
    "instrumental",
    "breakdown",
    "drop",
    "coda",
    "reff",
    "ref",
    "bait",
    "rap",
    "spoken",
];

/// Lines lyrics sites add that are never sung, lower case, as a start.
const NOISE_STARTS: &[&str] = &[
    "you might also like",
    "get tickets",
    "lyrics provided by",
    "lyrics licensed by",
    "paroles",
    "translations",
    "embed",
    "advertisement",
    "read more",
    "written by",
    "produced by",
    "lyrics by",
    "music by",
];

/// Tidies pasted lyrics: odd spaces made plain, section labels, numbering
/// and site furniture taken out, and blank lines kept to one at a time
/// between verses. Timed lines (`[01:02.03]…`) are left as they are.
pub fn tidy(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for raw in text.lines() {
        let line = plain_spaces(raw);
        if line.is_empty() {
            if out.last().is_some_and(|last| !last.is_empty()) {
                out.push(String::new());
            }
            continue;
        }
        if timed(&line) || tag(&line) {
            out.push(line);
            continue;
        }
        if is_label(&line) || is_noise(&line) || line.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let line = without_embed(&without_number(&line));
        if !line.is_empty() {
            out.push(line);
        }
    }
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    out.join("\n")
}

/// The lines of a song, timed where the listener tapped: `times[i]` is when
/// `lines[i]` starts, in milliseconds, or `None` for a line not tapped,
/// which keeps its place without a time. Blank lines are left out: in a
/// timed file they are spacing nobody can tap.
pub fn from_taps(lines: &[String], times: &[Option<i64>]) -> String {
    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| match times.get(index).copied().flatten() {
            Some(ms) => format!("{}{}", stamp(ms), line.trim()),
            None => line.trim().to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `[mm:ss.cc]`, the way LRC files write a time.
fn stamp(ms: i64) -> String {
    let ms = ms.max(0);
    let centis = (ms % 1000) / 10;
    let seconds = (ms / 1000) % 60;
    let minutes = ms / 60_000;
    format!("[{minutes:02}:{seconds:02}.{centis:02}]")
}

/// The line with every kind of space made one plain space, and trimmed.
fn plain_spaces(raw: &str) -> String {
    let mut line = String::with_capacity(raw.len());
    let mut gap = false;
    for c in raw.chars() {
        // Zero-width marks and the byte-order mark are not spaces to keep.
        if matches!(c, '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}') {
            continue;
        }
        if c.is_whitespace() {
            gap = true;
            continue;
        }
        if gap && !line.is_empty() {
            line.push(' ');
        }
        gap = false;
        line.push(c);
    }
    line
}

/// Whether the line starts with an LRC time such as `[01:02.03]`.
fn timed(line: &str) -> bool {
    let Some(rest) = line.strip_prefix('[') else {
        return false;
    };
    let Some((time, _)) = rest.split_once(']') else {
        return false;
    };
    let mut parts = time.splitn(2, ':');
    let minutes = parts.next().unwrap_or("");
    let seconds = parts.next().unwrap_or("");
    !minutes.is_empty()
        && minutes.chars().all(|c| c.is_ascii_digit())
        && !seconds.is_empty()
        && seconds.chars().all(|c| c.is_ascii_digit() || c == '.')
}

/// Whether the line is an LRC tag such as `[ar:Artist]` or `[offset:+100]`.
fn tag(line: &str) -> bool {
    const KEYS: &[&str] = &[
        "ar", "ti", "al", "au", "by", "offset", "length", "re", "ve", "tool",
    ];
    line.strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .and_then(|inner| inner.split_once(':'))
        .is_some_and(|(key, _)| KEYS.contains(&key.trim().to_lowercase().as_str()))
}

/// Whether the line is a section label: `[Chorus]`, `(Verse 2: Name)`,
/// `Reff:`, `Chorus x2`.
fn is_label(line: &str) -> bool {
    match (line.chars().next(), line.chars().last()) {
        // Anything in square or curly brackets alone on a line is a label.
        (Some('['), Some(']')) | (Some('{'), Some('}')) => true,
        // Round ones only when they name a section: a sung "(ooh, ooh)" is
        // in round brackets too.
        (Some('('), Some(')')) => {
            let lower = line[1..line.len() - 1].trim().to_lowercase();
            SECTIONS.iter().any(|section| {
                lower
                    .strip_prefix(section)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', ':', '-', '#']))
            })
        }
        // Without brackets, only the label and its count, or a colon after
        // it: "Hook me up" is sung, "Hook:" and "Chorus x2" are not.
        _ => {
            let colon = line.ends_with(':');
            let lower = line.trim_end_matches(':').trim().to_lowercase();
            SECTIONS.iter().any(|section| {
                lower.strip_prefix(section).is_some_and(|rest| {
                    let rest = rest.trim();
                    (colon && rest.chars().count() <= 24)
                        || rest.is_empty()
                        || rest.chars().all(|c| c.is_ascii_digit())
                        || rest
                            .strip_prefix('x')
                            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
                })
            })
        }
    }
}

/// Whether the line is something a lyrics site put there.
fn is_noise(line: &str) -> bool {
    let lower = line.to_lowercase();
    if lower.contains("http://") || lower.contains("https://") || lower.contains("www.") {
        return true;
    }
    // "12 Contributors", "1 Contributor", "Song Title Lyrics" headings.
    let counted = lower.split_once(' ').is_some_and(|(n, rest)| {
        n.chars().all(|c| c.is_ascii_digit()) && rest.starts_with("contributor")
    });
    // "See Artist Live", the tickets advert; "See you tomorrow" is sung.
    let live = lower.starts_with("see ") && lower.ends_with(" live");
    counted
        || live
        || lower.ends_with(" lyrics")
        || NOISE_STARTS.iter().any(|start| lower.starts_with(start))
            && (lower.len() < 60 || lower.starts_with("you might also like"))
}

/// The line without numbering in front: `1. `, `2) `, `03 - `.
fn without_number(line: &str) -> String {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 || digits > 3 {
        return line.to_string();
    }
    let rest = &line[digits..];
    for mark in [". ", ") ", " - ", ".\t"] {
        if let Some(words) = rest.strip_prefix(mark) {
            return words.trim().to_string();
        }
    }
    line.to_string()
}

/// The last line of a pasted page often ends in "…12Embed".
fn without_embed(line: &str) -> String {
    match line.strip_suffix("Embed") {
        Some(rest) => rest
            .trim_end_matches(|c: char| c.is_ascii_digit())
            .trim_end()
            .to_string(),
        None => line.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_words_come_out_clean() {
        let pasted = "3 Contributors\r\n\
            Lagu Uji Lyrics\r\n\
            [Verse 1]\r\n\
            1. Satu\u{00A0}\u{00A0}baris   pertama\r\n\
            2) Baris\tkedua\u{200B}\r\n\
            \r\n\
            \r\n\
            \r\n\
            [Chorus]\r\n\
            (Chorus x2)\r\n\
            Reff:\r\n\
            Na na na (ooh, ooh)\r\n\
            (ooh, yeah)\r\n\
            You might also like\r\n\
            See Onsa Live\r\n\
            https://contoh.invalid/lirik\r\n\
            7\r\n\
            99 balon di langit\r\n\
            See you tomorrow\r\n\
            Penutup12Embed\r\n\r\n";
        assert_eq!(
            tidy(pasted),
            "Satu baris pertama\n\
             Baris kedua\n\
             \n\
             Na na na (ooh, ooh)\n\
             (ooh, yeah)\n\
             99 balon di langit\n\
             See you tomorrow\n\
             Penutup"
        );
    }

    #[test]
    fn timed_lines_and_plain_words_are_left_alone() {
        let lrc = "[ar:Onsa]\n[00:01.00]Satu\n[00:02.50]Dua";
        assert_eq!(tidy(lrc), lrc);
        let plain = "Satu\nDua\n\nTiga\nHook me up\nBridge over the river";
        assert_eq!(tidy(plain), plain);
    }

    #[test]
    fn taps_become_times_the_lyrics_reader_reads_back() {
        let lines: Vec<String> = ["Satu", "", "Dua", "Tiga"]
            .iter()
            .map(|line| line.to_string())
            .collect();
        let text = from_taps(&lines, &[Some(1_000), None, Some(62_345), None]);
        assert_eq!(text, "[00:01.00]Satu\n[01:02.34]Dua\nTiga");
        let read = onsa_lyrics::lrc::parse(&text);
        assert!(read.synced());
        let times: Vec<Option<i64>> = read.lines.iter().map(|line| line.at_ms).collect();
        assert_eq!(times, [Some(1_000), Some(62_340), None]);
    }
}
