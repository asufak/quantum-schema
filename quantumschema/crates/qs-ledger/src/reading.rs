//! Reading a system through the ledger, and citing what was read.
//!
//! A reader that sees files only here leaves an exact account: which
//! lines of which file were shown. The ledger's states (read in full, in
//! part, searched) are then set from that account and not from what the
//! reader says it read, and a citation can be held to lines that were
//! shown (PQ-Trace 4.4 and 4.1, rule 6).
//!
//! Nothing is built, run, changed or fetched. A path that is not in the
//! ledger is refused, which keeps every read inside the boundary.

use crate::{locate, LedgerBuilder};
use qs_model::{Examined, Location};
use std::collections::{BTreeMap, BTreeSet};

/// Most lines one read returns.
pub const MOST_LINES: u32 = 400;
/// Most lines one citation may span: enough for a function's signature
/// and body, too few to cite a file in place of reading it.
pub const MOST_CITED: u32 = 40;
/// Fewest characters of a quotation, white space apart.
const SHORTEST_QUOTE: usize = 3;
/// A longer line is shown cut. It still counts as served: a quotation is
/// checked against the file, not against what was shown.
const LONGEST_SHOWN: usize = 1000;

/// What has been shown of one file.
#[derive(Debug, Default, Clone)]
struct Served {
    /// Lines shown, counted from 1.
    lines: BTreeSet<u32>,
    /// Lines the file has.
    total: u32,
    /// True once the whole file was searched.
    searched: bool,
}

impl Served {
    /// `1-80, 120-130`.
    fn ranges(&self) -> String {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for line in &self.lines {
            match out.last_mut() {
                Some((_, end)) if *end + 1 == *line => *end = *line,
                _ => out.push((*line, *line)),
            }
        }
        out.iter()
            .map(|(a, b)| {
                if a == b {
                    a.to_string()
                } else {
                    format!("{a}-{b}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Lines of a file, as served.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lines {
    pub lines_in_file: u32,
    pub from: u32,
    pub to: u32,
    /// Each line with its number.
    pub lines: Vec<(u32, String)>,
}

/// One line that matched a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    pub file: String,
    pub line: u32,
    pub text: String,
}

/// The result of a search.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Found {
    pub files_searched: u64,
    pub files_not_text: u64,
    pub files_with_a_match: u64,
    /// Every matching line, shown or not.
    pub matched: u64,
    /// The matches returned, at most the limit asked for.
    pub matches: Vec<Match>,
}

/// How much was served.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ServedCounts {
    pub files_in_full: u64,
    pub files_in_part: u64,
    pub lines: u64,
    /// Files searched of which no line was shown.
    pub files_searched_only: u64,
}

/// What was served of one file, as kept between processes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedFile {
    pub path: String,
    /// First and last line of each run of lines served.
    pub ranges: Vec<(u32, u32)>,
    pub searched: bool,
}

/// The lines of a text: split on `\n`, as a citation's hash counts them.
/// A last line that is empty, after a final newline, is not a line.
pub fn lines_of(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    lines
}

/// Runs of white space as one space, ends trimmed: a quotation is not
/// refused for how it was wrapped or indented.
fn plain(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn shown(line: &str) -> String {
    if line.len() <= LONGEST_SHOWN {
        return line.to_string();
    }
    let mut end = LONGEST_SHOWN;
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    format!("{} [line cut: {} bytes in all]", &line[..end], line.len())
}

/// The text of a file inside the boundary, as it was when the boundary
/// was scanned. A file changed since is refused: a citation would be of
/// something else than the files the assessment is about.
pub fn text_of(builder: &LedgerBuilder, path: &str) -> Result<String, String> {
    let bytes = builder.read(path).map_err(|_| {
        format!("{path} is not a file of the examined system; list_files gives the paths")
    })?;
    if builder
        .file(path)
        .is_some_and(|file| file.sha256 != crate::sha256_hex(&bytes))
    {
        return Err(format!(
            "{path} has changed since this assessment read the system; an assessment is of the files as they were. Put the file back, or assess the changed system anew in another output directory"
        ));
    }
    String::from_utf8(bytes).map_err(|_| format!("{path} is not text and cannot be served"))
}

/// The account of what one reader was shown.
#[derive(Debug, Default, Clone)]
pub struct Reading {
    served: BTreeMap<String, Served>,
}

impl Reading {
    /// Lines of this file shown so far.
    pub fn lines_served(&self, path: &str) -> usize {
        self.served.get(path).map_or(0, |s| s.lines.len())
    }

    fn was_served(&self, path: &str, line: u32) -> bool {
        self.served
            .get(path)
            .is_some_and(|served| served.lines.contains(&line))
    }

    /// Records lines as shown and moves the file in the ledger.
    fn serve(
        &mut self,
        builder: &mut LedgerBuilder,
        path: &str,
        total: u32,
        lines: impl IntoIterator<Item = u32>,
    ) {
        let served = self.served.entry(path.to_string()).or_default();
        served.total = total;
        served.lines.extend(lines);
        let (examined, reason) = if served.lines.len() as u32 >= total {
            (
                Examined::ReadFull,
                "Served to the assistant in full".to_string(),
            )
        } else {
            (
                Examined::ReadPart,
                format!(
                    "Lines served to the assistant: {} of {total}",
                    served.ranges()
                ),
            )
        };
        builder.mark(path, examined, Some(&reason));
    }

    /// Serves lines `from..=to` of a file, at most [`MOST_LINES`]. Without
    /// `to`, as many as one read returns.
    pub fn read(
        &mut self,
        builder: &mut LedgerBuilder,
        path: &str,
        from: Option<u32>,
        to: Option<u32>,
    ) -> Result<Lines, String> {
        let text = text_of(builder, path)?;
        let lines = lines_of(&text);
        let total = lines.len() as u32;
        let from = from.unwrap_or(1);
        if from > total.max(1) {
            return Err(format!("{path} has {total} lines; from_line is {from}"));
        }
        let to = to.unwrap_or(from.saturating_add(MOST_LINES - 1)).min(total);
        if to < from && total > 0 {
            return Err(format!("to_line {to} is before from_line {from}"));
        }
        let to = to.min(from.saturating_add(MOST_LINES - 1));
        let numbered = (from..=to)
            .filter(|n| *n <= total)
            .map(|n| (n, shown(lines[(n - 1) as usize])))
            .collect();
        self.serve(builder, path, total, from..=to);
        Ok(Lines {
            lines_in_file: total,
            from,
            to,
            lines: numbered,
        })
    }

    /// Every line under `under` that contains `wanted` as written. The
    /// lines returned count as served; a file with none is marked as
    /// searched, not as read.
    pub fn search(
        &mut self,
        builder: &mut LedgerBuilder,
        wanted: &str,
        under: &str,
        ignore_case: bool,
        limit: usize,
    ) -> Result<Found, String> {
        if wanted.trim().len() < 2 {
            return Err("text must be at least two characters".to_string());
        }
        let needle = if ignore_case {
            wanted.to_lowercase()
        } else {
            wanted.to_string()
        };
        let mut found = Found::default();
        for path in builder.paths() {
            if !path.starts_with(under) {
                continue;
            }
            let Ok(text) = text_of(builder, &path) else {
                found.files_not_text += 1;
                continue;
            };
            found.files_searched += 1;
            let lines = lines_of(&text);
            let mut shown_here = Vec::new();
            let mut any = false;
            for (index, line) in lines.iter().enumerate() {
                let hit = if ignore_case {
                    line.to_lowercase().contains(&needle)
                } else {
                    line.contains(&needle)
                };
                if !hit {
                    continue;
                }
                found.matched += 1;
                any = true;
                if found.matches.len() < limit {
                    found.matches.push(Match {
                        file: path.clone(),
                        line: index as u32 + 1,
                        text: shown(line),
                    });
                    shown_here.push(index as u32 + 1);
                }
            }
            found.files_with_a_match += u64::from(any);
            let entry = self.served.entry(path.clone()).or_default();
            entry.total = lines.len() as u32;
            entry.searched = true;
            if shown_here.is_empty() {
                builder.mark(
                    &path,
                    Examined::Searched,
                    Some("Searched for text at the assistant's request; no line of it was served"),
                );
            } else {
                self.serve(builder, &path, lines.len() as u32, shown_here);
            }
        }
        Ok(found)
    }

    /// Checks a citation and returns the place with the hash of its
    /// lines. Refused unless the file is in the ledger, the lines exist
    /// and were served, and the quotation is on them. `name` is what the
    /// citation is called in the refusal.
    ///
    /// This shows that the text is there. It does not show that the text
    /// means what the reader says.
    pub fn cite(
        &self,
        builder: &LedgerBuilder,
        file: &str,
        start: u32,
        end: u32,
        quote: &str,
        name: &str,
    ) -> Result<Location, String> {
        let quote = plain(quote);
        if end < start {
            return Err(format!(
                "{name}: line_end {end} is before line_start {start}"
            ));
        }
        if end - start >= MOST_CITED {
            return Err(format!(
                "{name}: {} lines are cited; a citation spans at most {MOST_CITED}. Cite the lines that carry the fact",
                end - start + 1
            ));
        }
        if quote.chars().filter(|c| !c.is_whitespace()).count() < SHORTEST_QUOTE {
            return Err(format!(
                "{name}: the quotation must have at least {SHORTEST_QUOTE} characters"
            ));
        }
        let text = text_of(builder, file)?;
        let lines = lines_of(&text);
        if end as usize > lines.len() {
            return Err(format!(
                "{name}: {file} has {} lines; lines {start} to {end} were cited",
                lines.len()
            ));
        }
        let unseen: Vec<String> = (start..=end)
            .filter(|line| !self.was_served(file, *line))
            .map(|line| line.to_string())
            .collect();
        if !unseen.is_empty() {
            return Err(format!(
                "{name}: this session has not served {file} line {}. Read the lines with read_file, then state the fact",
                unseen.join(", ")
            ));
        }
        let cited = plain(&lines[(start - 1) as usize..end as usize].join("\n"));
        if !cited.contains(&quote) {
            return Err(format!(
                "{name}: the quotation is not on {file} lines {start} to {end}. Those lines read: {cited}"
            ));
        }
        locate(file, text.as_bytes(), start, end)
            .ok_or_else(|| format!("{name}: {file} lines {start} to {end} could not be hashed"))
    }

    /// The account in a form that can be kept between processes: for
    /// each file the ranges of lines served and whether it was searched.
    pub fn saved(&self) -> Vec<SavedFile> {
        self.served
            .iter()
            .map(|(path, served)| {
                let mut ranges: Vec<(u32, u32)> = Vec::new();
                for line in &served.lines {
                    match ranges.last_mut() {
                        Some((_, end)) if *end + 1 == *line => *end = *line,
                        _ => ranges.push((*line, *line)),
                    }
                }
                SavedFile {
                    path: path.clone(),
                    ranges,
                    searched: served.searched,
                }
            })
            .collect()
    }

    /// Takes up a kept account on the same files and marks the ledger
    /// from it. A file that is no longer there, or a line past a file's
    /// end, is left out: it was not served of these files.
    pub fn restore(builder: &mut LedgerBuilder, saved: &[SavedFile]) -> Reading {
        let mut reading = Reading::default();
        for file in saved {
            let Ok(text) = text_of(builder, &file.path) else {
                continue;
            };
            let total = lines_of(&text).len() as u32;
            let lines: Vec<u32> = file
                .ranges
                .iter()
                .flat_map(|(from, to)| *from..=(*to).min(total))
                .collect();
            if file.searched {
                let entry = reading.served.entry(file.path.clone()).or_default();
                entry.total = total;
                entry.searched = true;
                builder.mark(
                    &file.path,
                    Examined::Searched,
                    Some("Searched for text at the assistant's request; no line of it was served"),
                );
            }
            if !lines.is_empty() {
                reading.serve(builder, &file.path, total, lines);
            }
        }
        reading
    }

    pub fn counts(&self) -> ServedCounts {
        let mut counts = ServedCounts::default();
        for served in self.served.values() {
            counts.lines += served.lines.len() as u64;
            if served.lines.is_empty() {
                counts.files_searched_only += u64::from(served.searched);
            } else if served.lines.len() as u32 >= served.total {
                counts.files_in_full += 1;
            } else {
                counts.files_in_part += 1;
            }
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::walk::testdir::TestDir;

    fn sample(name: &str) -> (TestDir, LedgerBuilder) {
        let dir = TestDir::new(&format!("reading-{name}"));
        dir.write(
            "a.py",
            "import nacl\n\ndef sign(key, body):\n    return key.sign(body)\n",
        );
        dir.write("b.txt", "nothing here\n");
        let builder = LedgerBuilder::scan(&dir.0).unwrap();
        (dir, builder)
    }

    #[test]
    fn a_read_serves_lines_and_moves_the_file_in_the_ledger() {
        let (_dir, mut builder) = sample("read");
        let mut reading = Reading::default();
        let lines = reading
            .read(&mut builder, "a.py", Some(3), Some(3))
            .unwrap();
        assert_eq!(lines.lines, [(3, "def sign(key, body):".to_string())]);
        assert_eq!((lines.lines_in_file, lines.from, lines.to), (4, 3, 3));
        let file = builder.file("a.py").unwrap();
        assert_eq!(file.examined, Examined::ReadPart);
        assert_eq!(
            file.reason.as_deref(),
            Some("Lines served to the assistant: 3 of 4")
        );
        reading.read(&mut builder, "a.py", None, None).unwrap();
        assert_eq!(builder.file("a.py").unwrap().examined, Examined::ReadFull);
        assert_eq!(reading.counts().files_in_full, 1);
        assert!(reading
            .read(&mut builder, "../a.py", None, None)
            .unwrap_err()
            .contains("not a file of the examined system"));
    }

    #[test]
    fn a_search_serves_what_it_returns_and_marks_the_rest_searched() {
        let (_dir, mut builder) = sample("search");
        let mut reading = Reading::default();
        let found = reading.search(&mut builder, "SIGN", "", true, 1).unwrap();
        assert_eq!((found.files_searched, found.matched), (2, 2));
        assert_eq!(found.matches.len(), 1);
        assert_eq!(reading.lines_served("a.py"), 1);
        assert_eq!(builder.file("b.txt").unwrap().examined, Examined::Searched);
        assert_eq!(reading.counts().files_searched_only, 1);
    }

    #[test]
    fn a_file_changed_since_the_scan_is_not_served_or_cited() {
        let (dir, mut builder) = sample("changed");
        let mut reading = Reading::default();
        reading.read(&mut builder, "a.py", None, None).unwrap();
        dir.write("a.py", "import nacl\n\n\n    return key.sign(body)\n");
        for refusal in [
            reading
                .cite(&builder, "a.py", 4, 4, "key.sign(body)", "cite")
                .unwrap_err(),
            reading.read(&mut builder, "a.py", None, None).unwrap_err(),
        ] {
            assert!(refusal.contains("a.py has changed since"), "{refusal}");
        }
    }

    #[test]
    fn a_kept_account_is_taken_up_again() {
        let (_dir, mut builder) = sample("restore");
        let mut reading = Reading::default();
        reading
            .read(&mut builder, "a.py", Some(3), Some(4))
            .unwrap();
        reading
            .search(&mut builder, "nothing at all", "", false, 5)
            .unwrap();
        let mut saved = reading.saved();
        assert_eq!(saved[0].ranges, [(3, 4)]);
        saved[0].ranges.push((9, 12));
        let mut again = LedgerBuilder::scan(builder.root()).unwrap();
        let restored = Reading::restore(&mut again, &saved);
        assert_eq!(restored.lines_served("a.py"), 2);
        assert_eq!(restored.counts(), reading.counts());
        assert_eq!(again.file("a.py").unwrap().examined, Examined::ReadPart);
        assert_eq!(again.file("b.txt").unwrap().examined, Examined::Searched);
        assert!(restored
            .cite(&again, "a.py", 4, 4, "key.sign(body)", "cite")
            .is_ok());
    }

    #[test]
    fn a_citation_needs_served_lines_and_text_that_is_on_them() {
        let (_dir, mut builder) = sample("cite");
        let mut reading = Reading::default();
        let refusal = reading
            .cite(&builder, "a.py", 4, 4, "key.sign(body)", "cite")
            .unwrap_err();
        assert!(refusal.contains("has not served a.py line 4"), "{refusal}");
        reading.read(&mut builder, "a.py", Some(4), None).unwrap();
        let location = reading
            .cite(&builder, "a.py", 4, 4, "return   key.sign(body)", "cite")
            .unwrap();
        assert_eq!(
            location.text_sha256.unwrap(),
            crate::sha256_hex(b"    return key.sign(body)")
        );
        let refusal = reading
            .cite(&builder, "a.py", 4, 4, "key.verify(body)", "cite")
            .unwrap_err();
        assert!(
            refusal.contains("the quotation is not on a.py lines 4 to 4"),
            "{refusal}"
        );
    }
}
