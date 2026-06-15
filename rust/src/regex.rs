//! A tiny, dependency-free regular-expression engine.
//!
//! This is *not* a general-purpose regex crate — it exists solely to back
//! [`parsers::match_re`](crate::parsers::match_re) so the library keeps a small
//! dependency footprint. It supports the subset of syntax needed to scrape
//! values out of CLI output:
//!
//! - literal characters and the escapes `\d \D \w \W \s \S \. \\` etc.
//! - `.` (any char except newline)
//! - character classes `[...]` with ranges (`a-z`), negation (`[^...]`), and
//!   the predefined escapes inside them
//! - anchors `^` and `$`
//! - greedy quantifiers `*`, `+`, `?`, and `{m}`, `{m,}`, `{m,n}`
//! - a single capturing group `(...)`
//!
//! Matching is leftmost (it scans start positions left to right) with greedy
//! backtracking. That is sufficient for the documented use cases.

/// A compiled pattern.
pub struct Regex {
    nodes: Vec<Node>,
}

/// A successful match against an input string, with byte offsets recorded for
/// the whole match and the (optional) first capture group.
pub struct Match<'a> {
    input: &'a str,
    whole: (usize, usize),
    group1: Option<(usize, usize)>,
}

impl<'a> Match<'a> {
    /// The entire matched substring.
    pub fn whole(&self) -> &'a str {
        &self.input[self.whole.0..self.whole.1]
    }

    /// The `n`th capture group (1-based). Only group 1 is tracked.
    pub fn group(&self, n: usize) -> Option<&'a str> {
        if n == 1 {
            self.group1.map(|(s, e)| &self.input[s..e])
        } else {
            None
        }
    }
}

#[derive(Clone)]
enum Node {
    /// A single-character matcher with a greedy quantifier `{min, max}`.
    Quant {
        matcher: CharMatcher,
        min: usize,
        max: Option<usize>,
    },
    StartAnchor,
    EndAnchor,
    GroupStart,
    GroupEnd,
}

#[derive(Clone)]
enum CharMatcher {
    Literal(char),
    Any,
    Class {
        items: Vec<ClassItem>,
        negated: bool,
    },
}

#[derive(Clone)]
enum ClassItem {
    Char(char),
    Range(char, char),
    Digit,
    NotDigit,
    Word,
    NotWord,
    Space,
    NotSpace,
}

impl CharMatcher {
    fn matches(&self, c: char) -> bool {
        match self {
            CharMatcher::Literal(l) => *l == c,
            CharMatcher::Any => c != '\n',
            CharMatcher::Class { items, negated } => {
                let hit = items.iter().any(|it| it.matches(c));
                hit != *negated
            }
        }
    }
}

impl ClassItem {
    fn matches(&self, c: char) -> bool {
        match self {
            ClassItem::Char(x) => *x == c,
            ClassItem::Range(a, b) => *a <= c && c <= *b,
            ClassItem::Digit => c.is_ascii_digit(),
            ClassItem::NotDigit => !c.is_ascii_digit(),
            ClassItem::Word => c.is_alphanumeric() || c == '_',
            ClassItem::NotWord => !(c.is_alphanumeric() || c == '_'),
            ClassItem::Space => c.is_whitespace(),
            ClassItem::NotSpace => !c.is_whitespace(),
        }
    }
}

impl Regex {
    /// Compile a pattern. Invalid syntax panics — patterns are developer-supplied
    /// constants in this library's intended usage, not user input.
    pub fn compile(pattern: &str) -> Regex {
        let chars: Vec<char> = pattern.chars().collect();
        let mut nodes = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            match c {
                '^' => {
                    nodes.push(Node::StartAnchor);
                    i += 1;
                }
                '$' => {
                    nodes.push(Node::EndAnchor);
                    i += 1;
                }
                '(' => {
                    nodes.push(Node::GroupStart);
                    i += 1;
                }
                ')' => {
                    nodes.push(Node::GroupEnd);
                    i += 1;
                }
                _ => {
                    let (matcher, next) = parse_matcher(&chars, i);
                    i = next;
                    let (min, max, next) = parse_quantifier(&chars, i);
                    i = next;
                    nodes.push(Node::Quant { matcher, min, max });
                }
            }
        }
        Regex { nodes }
    }

    /// Find the leftmost match in `input`, if any.
    pub fn find<'a>(&self, input: &'a str) -> Option<Match<'a>> {
        let chars: Vec<char> = input.chars().collect();
        // Byte offset of each char index, plus a sentinel for end-of-string.
        let mut offsets: Vec<usize> = Vec::with_capacity(chars.len() + 1);
        let mut acc = 0;
        for c in &chars {
            offsets.push(acc);
            acc += c.len_utf8();
        }
        offsets.push(acc);

        let anchored_start = matches!(self.nodes.first(), Some(Node::StartAnchor));
        let last_start = chars.len();
        for start in 0..=last_start {
            if anchored_start && start != 0 {
                break;
            }
            let mut caps: (Option<usize>, Option<usize>) = (None, None);
            if let Some(end) = self.try_match(&chars, 0, start, &mut caps) {
                let group1 = match caps {
                    (Some(s), Some(e)) => Some((offsets[s], offsets[e])),
                    _ => None,
                };
                return Some(Match {
                    input,
                    whole: (offsets[start], offsets[end]),
                    group1,
                });
            }
        }
        None
    }

    /// Recursive backtracking matcher. Returns the char index just past the
    /// match on success. `caps` records the (start, end) char indices of the
    /// first capture group.
    fn try_match(
        &self,
        chars: &[char],
        node_idx: usize,
        pos: usize,
        caps: &mut (Option<usize>, Option<usize>),
    ) -> Option<usize> {
        if node_idx >= self.nodes.len() {
            return Some(pos);
        }
        match &self.nodes[node_idx] {
            Node::StartAnchor => {
                if pos == 0 {
                    self.try_match(chars, node_idx + 1, pos, caps)
                } else {
                    None
                }
            }
            Node::EndAnchor => {
                if pos == chars.len() {
                    self.try_match(chars, node_idx + 1, pos, caps)
                } else {
                    None
                }
            }
            Node::GroupStart => {
                let saved = *caps;
                caps.0 = Some(pos);
                if let Some(end) = self.try_match(chars, node_idx + 1, pos, caps) {
                    Some(end)
                } else {
                    *caps = saved;
                    None
                }
            }
            Node::GroupEnd => {
                let saved = caps.1;
                caps.1 = Some(pos);
                if let Some(end) = self.try_match(chars, node_idx + 1, pos, caps) {
                    Some(end)
                } else {
                    caps.1 = saved;
                    None
                }
            }
            Node::Quant { matcher, min, max } => {
                // Count the maximum run we can consume greedily.
                let mut count = 0;
                let cap = max.unwrap_or(usize::MAX);
                while count < cap
                    && pos + count < chars.len()
                    && matcher.matches(chars[pos + count])
                {
                    count += 1;
                }
                if count < *min {
                    return None;
                }
                // Greedy: try the longest run first, backtracking down to `min`.
                let mut take = count;
                loop {
                    if let Some(end) = self.try_match(chars, node_idx + 1, pos + take, caps) {
                        return Some(end);
                    }
                    if take == *min {
                        return None;
                    }
                    take -= 1;
                }
            }
        }
    }
}

fn parse_matcher(chars: &[char], i: usize) -> (CharMatcher, usize) {
    let c = chars[i];
    match c {
        '.' => (CharMatcher::Any, i + 1),
        '\\' => {
            let next = chars[i + 1];
            let item = escape_to_class_item(next);
            match item {
                Some(class) => (
                    CharMatcher::Class {
                        items: vec![class],
                        negated: false,
                    },
                    i + 2,
                ),
                None => (CharMatcher::Literal(next), i + 2),
            }
        }
        '[' => parse_class(chars, i),
        other => (CharMatcher::Literal(other), i + 1),
    }
}

fn parse_class(chars: &[char], i: usize) -> (CharMatcher, usize) {
    // chars[i] == '['
    let mut j = i + 1;
    let mut negated = false;
    if chars.get(j) == Some(&'^') {
        negated = true;
        j += 1;
    }
    let mut items = Vec::new();
    while j < chars.len() && chars[j] != ']' {
        if chars[j] == '\\' {
            let next = chars[j + 1];
            if let Some(class) = escape_to_class_item(next) {
                items.push(class);
            } else {
                items.push(ClassItem::Char(next));
            }
            j += 2;
            continue;
        }
        // Range like a-z.
        if j + 2 < chars.len() && chars[j + 1] == '-' && chars[j + 2] != ']' {
            items.push(ClassItem::Range(chars[j], chars[j + 2]));
            j += 3;
            continue;
        }
        items.push(ClassItem::Char(chars[j]));
        j += 1;
    }
    // Skip closing ']'.
    let end = if j < chars.len() { j + 1 } else { j };
    (CharMatcher::Class { items, negated }, end)
}

fn escape_to_class_item(c: char) -> Option<ClassItem> {
    match c {
        'd' => Some(ClassItem::Digit),
        'D' => Some(ClassItem::NotDigit),
        'w' => Some(ClassItem::Word),
        'W' => Some(ClassItem::NotWord),
        's' => Some(ClassItem::Space),
        'S' => Some(ClassItem::NotSpace),
        _ => None,
    }
}

fn parse_quantifier(chars: &[char], i: usize) -> (usize, Option<usize>, usize) {
    match chars.get(i) {
        Some('*') => (0, None, i + 1),
        Some('+') => (1, None, i + 1),
        Some('?') => (0, Some(1), i + 1),
        Some('{') => {
            // {m}, {m,}, {m,n}
            let mut j = i + 1;
            let mut min_str = String::new();
            while j < chars.len() && chars[j].is_ascii_digit() {
                min_str.push(chars[j]);
                j += 1;
            }
            let min: usize = min_str.parse().unwrap_or(0);
            let mut max = Some(min);
            if chars.get(j) == Some(&',') {
                j += 1;
                let mut max_str = String::new();
                while j < chars.len() && chars[j].is_ascii_digit() {
                    max_str.push(chars[j]);
                    j += 1;
                }
                max = if max_str.is_empty() {
                    None
                } else {
                    Some(max_str.parse().unwrap_or(min))
                };
            }
            if chars.get(j) == Some(&'}') {
                j += 1;
            }
            (min, max, j)
        }
        _ => (1, Some(1), i),
    }
}
