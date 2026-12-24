//! Warns when a string in Python test code only changed between upper and lower case (ADR 0058):
//! `"READ TERR 1"` to `"read terr 1"`, so the test no longer tries what the code can't read. Pure:
//! file contents in, findings out.

use crate::python::parse;
use crate::rules::from_change;
use crate::{ChangedFile, Finding};
use std::collections::{BTreeMap, HashMap, HashSet};

/// The strings of one version of a file, each with the class and function it is in
/// (`TestPay::test_total`, empty for a constant), and how often it is there.
type Strings = BTreeMap<(String, String), usize>;

/// One warning for each of `files` (test code) with such a change that isn't in `known` already,
/// as an expected value for example.
pub fn changed(files: &[&ChangedFile], known: &[Finding]) -> Vec<Finding> {
    files.iter().filter_map(|f| in_file(f, known)).collect()
}

fn in_file(file: &ChangedFile, known: &[Finding]) -> Option<Finding> {
    let (before, after) = (file.before.as_deref()?, file.after.as_deref()?);
    if !letters_differ(before, after) {
        return None;
    }
    // A file that can't be read blocks already.
    let (old, new) = (strings(before)?, strings(after)?);
    let less = |a: &Strings, b: &Strings| -> Vec<(String, String)> {
        let fewer = |(k, n): &(&(String, String), &usize)| b.get(*k).is_none_or(|m| m < *n);
        a.iter().filter(fewer).map(|(k, _)| k.clone()).collect()
    };
    let lower = |(place, text): &(String, String)| (place.clone(), text.to_lowercase());
    let added = less(&new, &old);
    let added: HashMap<_, _> = added.iter().map(|k| (lower(k), &k.1)).collect();
    let gone = less(&old, &new);
    let mut found = gone.iter().filter_map(|k| {
        let now = added.get(&lower(k))?;
        let (was, now) = (from_change(&k.1, now), from_change(now, &k.1));
        let mut here = known.iter().filter(|f| f.path == file.path);
        let says = |f: &Finding, text| f.message.contains(&format!("\"{text}\""));
        let shown = here.any(|f| says(f, &was) && says(f, &now));
        (!shown).then_some((&k.0, was, now))
    });
    let (place, was, now) = found.next()?;
    let more = found.count();
    Some(Finding {
        warn: true,
        path: file.path.clone(),
        message: format!(
            "a string{} changed only in upper and lower case (`{was}` before, now `{now}`){}. Check that \
             the code still handles the old one.",
            match place.is_empty() {
                true => String::new(),
                false => format!(" in `{place}`"),
            },
            match more {
                0 => String::new(),
                n => format!(", and {n} more"),
            },
        ),
    })
}

/// Whether a word in the lines that are gone is in the new lines in other letter case (`READ`,
/// `read`). In most changes none is, and parsing a big file takes far longer than this.
fn letters_differ(before: &str, after: &str) -> bool {
    let mut lines: HashMap<&str, isize> = HashMap::new();
    before
        .lines()
        .for_each(|l| *lines.entry(l).or_default() -= 1);
    after
        .lines()
        .for_each(|l| *lines.entry(l).or_default() += 1);
    let words = |sign: isize| -> HashSet<&str> {
        let changed = lines.iter().filter(|(_, n)| **n * sign > 0);
        changed
            .flat_map(|(l, _)| l.split(|c: char| !c.is_alphanumeric()))
            .collect()
    };
    let (gone, added) = (words(-1), words(1));
    let mut lower: HashMap<String, Vec<&str>> = HashMap::new();
    for word in added {
        lower.entry(word.to_lowercase()).or_default().push(word);
    }
    gone.iter().any(|g| {
        let same = lower.get(&g.to_lowercase());
        same.is_some_and(|same| same.iter().any(|a| a != g))
    })
}

fn strings(source: &str) -> Option<Strings> {
    let tree = parse(source).ok()?;
    let mut out = Strings::new();
    let mut stack = vec![(tree.root_node(), String::new())];
    let mut cursor = tree.walk();
    while let Some((n, mut place)) = stack.pop() {
        match n.kind() {
            "type" | "comment" => continue,
            // Its message checks nothing.
            "assert_statement" => {
                stack.extend(n.named_child(0).map(|condition| (condition, place)));
                continue;
            }
            // A docstring.
            "expression_statement"
                if n.named_child_count() == 1
                    && n.named_child(0).is_some_and(|c| c.kind() == "string") =>
            {
                continue;
            }
            "class_definition" | "function_definition" => {
                let name = n.child_by_field_name("name");
                let name = name.map_or("", |n| &source[n.byte_range()]);
                let dots = if place.is_empty() { "" } else { "::" };
                place = format!("{place}{dots}{name}");
            }
            "string_content" => {
                let mut text = source[n.byte_range()].to_string();
                // `\x1C` and `\x1c` are one character.
                for escape in n.named_children(&mut cursor) {
                    let at = escape.start_byte() + 2 - n.start_byte()
                        ..escape.end_byte() - n.start_byte();
                    if let Some(digits) = text.get_mut(at) {
                        digits.make_ascii_lowercase();
                    }
                }
                // Python reads a line break in a source file as `\n`, also on Windows.
                let text = text.replace("\r\n", "\n");
                *out.entry((place, text)).or_default() += 1;
                continue;
            }
            _ => {}
        }
        stack.extend(n.named_children(&mut cursor).map(|c| (c, place.clone())));
    }
    Some(out)
}
