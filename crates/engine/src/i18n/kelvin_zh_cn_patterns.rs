use std::collections::HashMap;
use std::sync::LazyLock;

const DATA: &str = include_str!("kelvin_zh_cn_patterns.tsv");

struct Pattern {
    literals: Vec<&'static str>,
    translation: &'static str,
}

struct PatternSet {
    entries: Vec<Pattern>,
    by_first: HashMap<char, Vec<usize>>,
    open: Vec<usize>,
}

static PATTERNS: LazyLock<PatternSet> = LazyLock::new(|| {
    let mut entries = Vec::new();
    let mut by_first: HashMap<char, Vec<usize>> = HashMap::new();
    let mut open = Vec::new();
    for (pattern, translation) in DATA.lines().filter_map(|line| line.split_once('\t')) {
        if !pattern.contains("{}") || translation.is_empty() {
            continue;
        }
        let literals: Vec<&'static str> = pattern.split("{}").collect();
        if literals.len() < 2 {
            continue;
        }
        let index = entries.len();
        match literals[0].chars().next() {
            Some(first) => by_first.entry(first).or_default().push(index),
            None => open.push(index),
        }
        entries.push(Pattern { literals, translation });
    }
    PatternSet { entries, by_first, open }
});

pub fn translate(message: &str) -> Option<String> {
    if !message.contains(' ') {
        return None;
    }
    if let Some(first) = message.chars().next()
        && let Some(indices) = PATTERNS.by_first.get(&first)
    {
        for &index in indices {
            if let Some(result) = apply(&PATTERNS.entries[index], message) {
                return Some(result);
            }
        }
    }
    for &index in &PATTERNS.open {
        if let Some(result) = apply(&PATTERNS.entries[index], message) {
            return Some(result);
        }
    }
    None
}

fn apply(pattern: &Pattern, message: &str) -> Option<String> {
    let count = pattern.literals.len() - 1;
    let prefix = pattern.literals[0];
    let suffix = pattern.literals[count];
    if message.len() <= prefix.len() + suffix.len() || !message.starts_with(prefix) || !message.ends_with(suffix) {
        return None;
    }
    let mut captures = Vec::with_capacity(count);
    let mut rest = &message[prefix.len()..message.len() - suffix.len()];
    for literal in &pattern.literals[1..count] {
        if literal.is_empty() {
            return None;
        }
        let position = rest.find(literal)?;
        captures.push(&rest[..position]);
        rest = &rest[position + literal.len()..];
    }
    captures.push(rest);
    Some(substitute(pattern.translation, &captures))
}

fn substitute(template: &str, captures: &[&str]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        match after[..close].parse::<usize>().ok().and_then(|index| captures.get(index)) {
            Some(value) => out.push_str(value),
            None => out.push_str(&rest[open..open + close + 2]),
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}
