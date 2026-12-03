//! The baseline (RENCANA-INTI I0): what the interface can see of the backend,
//! written down so that moving code into `onsa-core` cannot change it unseen.
//!
//! Three things are recorded under `tests/baseline/`:
//!
//! - `commands.txt`: every command the window may call, with the arguments
//!   it takes from the interface and what it answers;
//! - `ipc-types.txt`: every type serde reads or writes, reduced to what
//!   decides its JSON (fields, variants, types, `serde` and `cfg`
//!   attributes). Comments, other derives, visibility, formatting and module
//!   paths are left out, so a type can move between files and crates freely;
//! - `events.txt`: the name of every event the backend sends.
//!
//! The tests read the source rather than running the application: a command
//! or type is part of the contract wherever it lives. When a change to the
//! contract is meant, run the tests once with `ONSA_BASELINE_UPDATE=1` and
//! commit the new files together with the change.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const UPDATE_VAR: &str = "ONSA_BASELINE_UPDATE";

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn workspace_dir() -> PathBuf {
    manifest_dir()
        .parent()
        .expect("src-tauri sits inside the workspace")
        .to_path_buf()
}

/// Every `.rs` file under `dir`, in a fixed order.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// The application's own source, then the source of every workspace crate.
fn all_sources() -> Vec<PathBuf> {
    let mut files = rust_files(&manifest_dir().join("src"));
    let crates = workspace_dir().join("crates");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&crates)
        .unwrap()
        .map(|entry| entry.unwrap().path().join("src"))
        .filter(|src| src.is_dir())
        .collect();
    dirs.sort();
    for dir in dirs {
        files.extend(rust_files(&dir));
    }
    files
}

/// A file's code without comments and without its `#[cfg(test)]` modules.
fn code_of(path: &Path) -> Vec<char> {
    let text = std::fs::read_to_string(path).unwrap().replace('\r', "");
    drop_test_modules(&strip_comments(&text.chars().collect::<Vec<_>>()))
}

// ---------------------------------------------------------------------------
// Reading Rust source, just far enough

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Where the string, raw string or character literal starting at `i` ends
/// (exclusive), or `None` when no literal starts there. Lifetimes are not
/// literals.
fn literal_end(s: &[char], i: usize) -> Option<usize> {
    let before_is_ident = i > 0 && is_ident(s[i - 1]);
    match s[i] {
        '"' => {
            let mut j = i + 1;
            while j < s.len() {
                match s[j] {
                    '\\' => j += 2,
                    '"' => return Some(j + 1),
                    _ => j += 1,
                }
            }
            Some(s.len())
        }
        'r' if !before_is_ident || (i > 0 && s[i - 1] == 'b' && (i < 2 || !is_ident(s[i - 2]))) => {
            let mut j = i + 1;
            let mut hashes = 0;
            while j < s.len() && s[j] == '#' {
                hashes += 1;
                j += 1;
            }
            if j >= s.len() || s[j] != '"' {
                return None;
            }
            j += 1;
            while j < s.len() {
                if s[j] == '"'
                    && s[j + 1..]
                        .iter()
                        .take(hashes)
                        .filter(|&&c| c == '#')
                        .count()
                        == hashes
                {
                    return Some(j + 1 + hashes);
                }
                j += 1;
            }
            Some(s.len())
        }
        '\'' => {
            if s.get(i + 1) == Some(&'\\') {
                let mut j = i + 3;
                while j < s.len() && s[j] != '\'' {
                    j += 1;
                }
                Some(j + 1)
            } else if s.get(i + 2) == Some(&'\'') {
                Some(i + 3)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn strip_comments(s: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if let Some(end) = literal_end(s, i) {
            out.extend_from_slice(&s[i..end.min(s.len())]);
            i = end;
        } else if s[i] == '/' && s.get(i + 1) == Some(&'/') {
            while i < s.len() && s[i] != '\n' {
                i += 1;
            }
        } else if s[i] == '/' && s.get(i + 1) == Some(&'*') {
            let mut depth = 0;
            while i < s.len() {
                if s[i] == '/' && s.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if s[i] == '*' && s.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            out.push(' ');
        } else {
            out.push(s[i]);
            i += 1;
        }
    }
    out
}

/// The index just past the bracket that closes the one at `open`.
fn close_of(s: &[char], open: usize) -> usize {
    let (up, down) = match s[open] {
        '{' => ('{', '}'),
        '(' => ('(', ')'),
        '[' => ('[', ']'),
        '<' => ('<', '>'),
        other => panic!("{other} opens nothing"),
    };
    let mut depth = 0;
    let mut i = open;
    while i < s.len() {
        if let Some(end) = literal_end(s, i) {
            i = end;
            continue;
        }
        if s[i] == up {
            depth += 1;
        } else if s[i] == down && !(down == '>' && i > 0 && s[i - 1] == '-') {
            depth -= 1;
            if depth == 0 {
                return i + 1;
            }
        }
        i += 1;
    }
    panic!("a bracket that never closes")
}

fn find(s: &[char], from: usize, needle: &str) -> Option<usize> {
    let needle: Vec<char> = needle.chars().collect();
    let mut i = from;
    while i + needle.len() <= s.len() {
        if let Some(end) = literal_end(s, i) {
            i = end;
            continue;
        }
        if s[i..i + needle.len()] == needle[..] {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn skip_space(s: &[char], mut i: usize) -> usize {
    while i < s.len() && s[i].is_whitespace() {
        i += 1;
    }
    i
}

fn starts_with(s: &[char], i: usize, word: &str) -> bool {
    let word: Vec<char> = word.chars().collect();
    s.len() >= i + word.len() && s[i..i + word.len()] == word[..]
}

/// Skips `#[...]` attributes and a visibility, returning where the item's
/// own keyword starts.
fn skip_attributes_and_visibility(s: &[char], mut i: usize) -> usize {
    loop {
        i = skip_space(s, i);
        if starts_with(s, i, "#[") {
            i = close_of(s, i + 1);
        } else if starts_with(s, i, "pub") && !s.get(i + 3).copied().is_some_and(is_ident) {
            i = skip_space(s, i + 3);
            if s.get(i) == Some(&'(') {
                i = close_of(s, i);
            }
        } else {
            return i;
        }
    }
}

fn drop_test_modules(s: &[char]) -> Vec<char> {
    let mut out = s.to_vec();
    while let Some(at) = find(&out, 0, "#[cfg(test)]") {
        let after = skip_attributes_and_visibility(&out, at);
        if !starts_with(&out, after, "mod ") {
            // A test-only item that is not a module: keep it, look further.
            let rest = drop_test_modules(&out[after..]);
            out.truncate(after);
            out.extend(rest);
            return out;
        }
        let end = match find(&out, after, "{") {
            Some(open) if find(&out, after, ";").is_none_or(|semi| semi > open) => {
                close_of(&out, open)
            }
            _ => find(&out, after, ";").map_or(out.len(), |semi| semi + 1),
        };
        out.drain(at..end);
    }
    out
}

/// One line for a piece of code: only `serde`, `cfg` and the serde derives
/// among its attributes, no visibility, no module paths, no layout.
fn normalize(s: &[char]) -> String {
    // Attributes first.
    let mut kept = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if let Some(end) = literal_end(s, i) {
            kept.extend_from_slice(&s[i..end.min(s.len())]);
            i = end;
            continue;
        }
        if starts_with(s, i, "#[") {
            let end = close_of(s, i + 1);
            let inner: String = s[i + 2..end - 1].iter().collect();
            let inner = inner.trim();
            if inner.starts_with("serde") || inner.starts_with("cfg") {
                kept.extend_from_slice(&s[i..end]);
            } else if let Some(list) = inner.strip_prefix("derive") {
                let mut names: Vec<&str> = list
                    .trim_matches(|c: char| c == '(' || c == ')' || c.is_whitespace())
                    .split(',')
                    .map(|name| name.trim().rsplit("::").next().unwrap_or(""))
                    .filter(|name| *name == "Serialize" || *name == "Deserialize")
                    .collect();
                names.sort();
                if !names.is_empty() {
                    kept.extend(format!("#[derive({})]", names.join(",")).chars());
                }
            }
            i = end;
            continue;
        }
        kept.push(s[i]);
        i += 1;
    }

    // Then words: visibility and paths go, whitespace only between words.
    let s = kept;
    let mut out = String::new();
    let mut i = 0;
    let mut pending_space = false;
    while i < s.len() {
        if let Some(end) = literal_end(s.as_slice(), i) {
            if pending_space && out.chars().last().is_some_and(is_ident) {
                out.push(' ');
            }
            pending_space = false;
            out.extend(&s[i..end.min(s.len())]);
            i = end;
            continue;
        }
        let c = s[i];
        if c.is_whitespace() {
            pending_space = true;
            i += 1;
            continue;
        }
        if is_ident(c) && !(i > 0 && is_ident(s[i - 1])) {
            let mut j = i;
            while j < s.len() && is_ident(s[j]) {
                j += 1;
            }
            let word: String = s[i..j].iter().collect();
            let k = skip_space(&s, j);
            if starts_with(&s, k, "::") {
                // A module path: only its last segment says anything.
                i = skip_space(&s, k + 2);
                continue;
            }
            if word == "pub" {
                i = skip_space(&s, j);
                if s.get(i) == Some(&'(') {
                    i = close_of(&s, i);
                }
                continue;
            }
            if word == "mut" {
                i = j;
                continue;
            }
            if pending_space && out.chars().last().is_some_and(is_ident) {
                out.push(' ');
            }
            pending_space = false;
            out.push_str(&word);
            i = j;
            continue;
        }
        if starts_with(&s, i, "::") {
            i += 2;
            continue;
        }
        pending_space = false;
        out.push(c);
        i += 1;
    }
    // A trailing comma is layout, not meaning.
    for close in ["}", ")", ">", "]"] {
        out = out.replace(&format!(",{close}"), close);
    }
    out
}

// ---------------------------------------------------------------------------
// What is collected

/// Every type that derives `Serialize` or `Deserialize`.
fn ipc_types() -> Vec<String> {
    let mut lines = Vec::new();
    for path in all_sources() {
        let s = code_of(&path);
        let mut from = 0;
        while let Some(at) = find(&s, from, "#[derive(") {
            let attr_end = close_of(&s, at + 1);
            from = attr_end;
            let derive: String = s[at..attr_end].iter().collect();
            let wanted = derive
                .split(|c: char| !is_ident(c))
                .any(|word| word == "Serialize" || word == "Deserialize");
            if !wanted {
                continue;
            }
            // Attributes written above the derive belong to the item too.
            let mut start = at;
            loop {
                let before: String = s[..start].iter().collect();
                let trimmed = before.trim_end();
                if !trimmed.ends_with(']') {
                    break;
                }
                let close = trimmed.chars().count() - 1;
                let mut depth = 0;
                let mut j = close;
                let open = loop {
                    match s[j] {
                        ']' => depth += 1,
                        '[' => {
                            depth -= 1;
                            if depth == 0 {
                                break j;
                            }
                        }
                        _ => {}
                    }
                    j -= 1;
                };
                if open == 0 || s[open - 1] != '#' {
                    break;
                }
                start = open - 1;
            }
            let keyword = skip_attributes_and_visibility(&s, attr_end);
            let mut i = keyword;
            let end = loop {
                match s[i] {
                    '<' => i = close_of(&s, i),
                    '{' => break close_of(&s, i),
                    ';' => break i + 1,
                    '(' => {
                        let after = close_of(&s, i);
                        break find(&s, after, ";").map_or(after, |semi| semi + 1);
                    }
                    _ => i += 1,
                }
            };
            lines.push(normalize(&s[start..end]));
            from = end;
        }
    }
    lines.sort();
    lines
}

/// The names `generate_handler!` registers, as the interface calls them.
fn registered_commands() -> Vec<String> {
    let s = code_of(&manifest_dir().join("src").join("lib.rs"));
    let at = find(&s, 0, "generate_handler!").expect("lib.rs registers its commands");
    let open = find(&s, at, "[").unwrap();
    let list: String = s[open + 1..close_of(&s, open) - 1].iter().collect();
    let mut names: Vec<String> = list
        .split(',')
        .map(|item| {
            item.trim()
                .rsplit("::")
                .next()
                .unwrap_or("")
                .trim()
                .to_string()
        })
        .filter(|name| !name.is_empty())
        .collect();
    names.sort();
    names
}

/// Arguments Tauri fills in itself, which the interface never sends.
fn injected(ty: &str) -> bool {
    ["State<", "AppHandle", "Window", "Webview"]
        .iter()
        .any(|prefix| ty.starts_with(prefix))
}

/// Every `#[tauri::command]` in the application: name → its signatures.
fn command_signatures() -> BTreeMap<String, Vec<String>> {
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in rust_files(&manifest_dir().join("src")) {
        let s = code_of(&path);
        let mut from = 0;
        while let Some(at) = find(&s, from, "#[tauri::command") {
            let attr_end = close_of(&s, at + 1);
            let attr = normalize(&s[at..attr_end]);
            let fn_at = find(&s, attr_end, "fn ").expect("a command is a function");
            let name_start = skip_space(&s, fn_at + 3);
            let mut i = name_start;
            while is_ident(s[i]) {
                i += 1;
            }
            let name: String = s[name_start..i].iter().collect();
            i = skip_space(&s, i);
            if s[i] == '<' {
                i = close_of(&s, i);
            }
            let params_end = close_of(&s, i);
            let params = &s[i + 1..params_end - 1];
            let body = find(&s, params_end, "{").unwrap();
            let returns = normalize(&s[params_end..body]);

            let mut kept = Vec::new();
            let mut depth = 0;
            let mut piece = Vec::new();
            for &c in params.iter().chain(std::iter::once(&',')) {
                match c {
                    '<' | '(' | '[' => depth += 1,
                    '>' | ')' | ']' => depth -= 1,
                    _ => {}
                }
                if c == ',' && depth == 0 {
                    let param = normalize(&piece);
                    piece.clear();
                    if param.is_empty() {
                        continue;
                    }
                    let ty = param.split_once(':').map_or("", |(_, ty)| ty);
                    if !injected(ty) {
                        kept.push(param);
                    }
                } else {
                    piece.push(c);
                }
            }
            let attr = attr.trim_start_matches("#[command").trim_end_matches(']');
            found
                .entry(name.clone())
                .or_default()
                .push(format!("{name}{attr}({}){returns}", kept.join(", ")));
            from = body;
        }
    }
    found
}

/// Every event name: the `*_EVENT` constants, and any name given to `emit`
/// as a literal.
fn event_names() -> Vec<String> {
    let mut names = BTreeSet::new();
    for path in all_sources() {
        let s = code_of(&path);
        let mut from = 0;
        while let Some(at) = find(&s, from, "const ") {
            from = at + 6;
            let name_start = skip_space(&s, from);
            let mut i = name_start;
            while i < s.len() && is_ident(s[i]) {
                i += 1;
            }
            let name: String = s[name_start..i].iter().collect();
            if !name.ends_with("_EVENT") {
                continue;
            }
            // `find` steps over literals, so the value is looked for by hand.
            let mut quote = i;
            while s[quote] != '"' {
                assert!(s[quote] != ';', "{name} is not a string constant");
                quote += 1;
            }
            let end = literal_end(&s, quote).unwrap();
            names.insert(s[quote + 1..end - 1].iter().collect::<String>());
        }
        for call in [".emit(", ".emit_to("] {
            let mut from = 0;
            while let Some(at) = find(&s, from, call) {
                from = at + call.len();
                let arg = skip_space(&s, from);
                if s[arg] == '"' {
                    let end = literal_end(&s, arg).unwrap();
                    names.insert(s[arg + 1..end - 1].iter().collect::<String>());
                }
            }
        }
    }
    names.into_iter().collect()
}

// ---------------------------------------------------------------------------
// Comparing with what is written down

fn check(file: &str, header: &str, lines: &[String]) {
    let path = manifest_dir().join("tests").join("baseline").join(file);
    if std::env::var_os(UPDATE_VAR).is_some() {
        let mut text = String::new();
        for line in header.lines() {
            text.push_str(&format!("// {line}\n"));
        }
        for line in lines {
            text.push_str(line);
            text.push('\n');
        }
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        return;
    }
    let recorded = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| {
            panic!(
                "{} is missing; run with {UPDATE_VAR}=1 once",
                path.display()
            )
        })
        .replace('\r', "");
    let recorded: BTreeSet<&str> = recorded
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .collect();
    let now: BTreeSet<&str> = lines.iter().map(String::as_str).collect();
    let gone: Vec<&&str> = recorded.difference(&now).collect();
    let new: Vec<&&str> = now.difference(&recorded).collect();
    assert!(
        gone.is_empty() && new.is_empty(),
        "the baseline in {file} no longer holds.\n\nRecorded, now gone or changed:\n{}\n\nNew or changed:\n{}\n\n\
         If this change to what the interface sees is intended, run the tests with {UPDATE_VAR}=1 \
         and commit tests/baseline/{file} with it.",
        gone.iter().map(|line| format!("  - {line}")).collect::<Vec<_>>().join("\n"),
        new.iter().map(|line| format!("  + {line}")).collect::<Vec<_>>().join("\n"),
    );
}

#[test]
fn the_commands_are_the_ones_recorded() {
    let registered = registered_commands();
    let signatures = command_signatures();
    let mut lines = Vec::new();
    for name in &registered {
        let found = signatures.get(name).unwrap_or_else(|| {
            panic!("`{name}` is registered but no #[tauri::command] fn {name} was found")
        });
        lines.extend(found.iter().cloned());
    }
    check(
        "commands.txt",
        &format!(
            "Commands the interface may call ({} registered in lib.rs), with the\n\
             arguments it sends and what they answer. Arguments Tauri fills in\n\
             itself (State, AppHandle, Window) are left out. RENCANA-INTI I0.",
            registered.len()
        ),
        &lines,
    );
}

#[test]
fn the_ipc_types_are_the_ones_recorded() {
    let types = ipc_types();
    assert!(
        types.len() > 100,
        "only {} serde types found; the reader is lost",
        types.len()
    );
    check(
        "ipc-types.txt",
        &format!(
            "Every type serde reads or writes ({}), reduced to what decides its JSON.\n\
             RENCANA-INTI I0.",
            types.len()
        ),
        &types,
    );
}

#[test]
fn the_events_are_the_ones_recorded() {
    let names = event_names();
    check(
        "events.txt",
        &format!(
            "Every event the backend sends ({}). RENCANA-INTI I0.",
            names.len()
        ),
        &names,
    );
}

#[test]
fn the_reader_understands_what_it_reads() {
    let code: Vec<char> = r##"
        // a comment with "quotes" and #[derive(Serialize)]
        /// docs
        #[derive(Debug, Clone, serde::Serialize)]
        #[serde(rename_all = "camelCase")]
        pub(crate) struct Thing<'a> {
            /* nested /* comment */ here */
            pub track_id: crate::dto::Id,
            #[allow(dead_code)]
            label: &'a str,
            brace: char, // '{'
        }
        #[cfg(test)]
        mod tests {
            #[derive(Serialize)]
            struct Hidden;
        }
    "##
    .chars()
    .collect();
    let stripped = drop_test_modules(&strip_comments(&code));
    let text: String = stripped.iter().collect();
    assert!(!text.contains("Hidden") && !text.contains("docs") && !text.contains("nested"));
    let at = find(&stripped, 0, "#[derive(").unwrap();
    let end = close_of(&stripped, find(&stripped, at + 9, "{").unwrap());
    assert_eq!(
        normalize(&stripped[at..end]),
        "#[derive(Serialize)]#[serde(rename_all=\"camelCase\")]struct Thing<'a>{track_id:Id,label:&'a str,brace:char}"
    );
    let chars: Vec<char> = "'{' '\\'' 'a".chars().collect();
    assert_eq!(literal_end(&chars, 0), Some(3));
    assert_eq!(literal_end(&chars, 4), Some(8));
    assert_eq!(literal_end(&chars, 9), None);
}
