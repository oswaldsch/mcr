use regex::Regex;
use serde::Deserialize;
use std::{collections::HashMap, path::Path};

/// ugly but works
const SYNTAXES: &[&str] = &[
    include_str!("../syntax/rust.yaml"),
    include_str!("../syntax/c.yaml"),
    include_str!("../syntax/asm.yaml"),
    include_str!("../syntax/markdown.yaml"),
    include_str!("../syntax/default.yaml"),
];

enum Rule {
    Pattern {
        group_name: String,
        regex: Regex,
    },
    Region {
        group_name: String,
        start: Regex,
        end: Regex,
        skip: Option<Regex>,
        rules: Vec<Rule>,
    },
}

type LineState = Option<usize>;

pub struct Syntax {
    rules: Vec<Rule>,
}

#[derive(Deserialize)]
struct Detect {
    filename: String,
}

#[derive(Deserialize)]
struct RawSyntax {
    detect: Detect,
    rules: Vec<HashMap<String, RawRule>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawRule {
    Pattern(String),
    Region {
        start: String,
        end: String,
        skip: Option<String>,
        #[serde(default)]
        rules: Vec<HashMap<String, RawRule>>,
    },
}

impl Syntax {
    pub fn load(filename: &Path) -> Self {
        // ugly but works
        let raw = SYNTAXES
            .iter()
            .find_map(|syntax| {
                let syntax: RawSyntax = serde_saphyr::from_str(syntax).unwrap(); // SURELY i will never add broken syntax yamls
                Regex::new(&syntax.detect.filename)
                    .unwrap()
                    .is_match(&filename.to_string_lossy())
                    .then_some(syntax)
            })
            .expect("default.yaml has an empty detect regex so it always matches");

        let rules = Self::to_rules(raw.rules);

        Syntax { rules }
    }

    pub fn highlight(&self, line: &str, open: LineState) -> (Vec<Option<&str>>, LineState) {
        let mut highlights: Vec<Option<&str>> = vec![None; line.chars().count()];

        apply_patterns(line, &mut highlights, &self.rules, 0, line.len());

        let mut open = open;
        let mut pos = 0;
        loop {
            let (idx, region_start, search_from) = match open.take() {
                Some(idx) => (idx, 0, 0),
                None => {
                    let mut earliest: Option<(usize, regex::Match)> = None;
                    for (i, rule) in self.rules.iter().enumerate() {
                        if let Rule::Region { start, .. } = rule
                            && let Some(m) = start.find_at(line, pos)
                            && earliest.as_ref().is_none_or(|(_, e)| m.start() < e.start())
                        {
                            earliest = Some((i, m));
                        }
                    }
                    let Some((i, m)) = earliest else { break };
                    (i, m.start(), m.end())
                }
            };
            let Rule::Region {
                group_name,
                end,
                skip,
                rules: nested,
                ..
            } = &self.rules[idx]
            else {
                unreachable!()
            };
            if let Some(e) = find_end(line, search_from, end, skip.as_ref()) {
                let char_start = line[..region_start].chars().count();
                let char_end = line[..e].chars().count();
                highlights[char_start..char_end].fill(Some(group_name.as_str()));
                apply_patterns(line, &mut highlights, nested, search_from, e);
                pos = e
            } else {
                let char_start = line[..region_start].chars().count();
                highlights[char_start..line.chars().count()].fill(Some(group_name.as_str()));
                apply_patterns(line, &mut highlights, nested, search_from, line.len());
                return (highlights, Some(idx));
            }
        }
        (highlights, None)
    }

    fn to_rules(raw: Vec<HashMap<String, RawRule>>) -> Vec<Rule> {
        let mut rules = Vec::new();
        for (group_name, rule) in raw.into_iter().flatten() {
            match rule {
                RawRule::Pattern(pattern) => rules.push(Rule::Pattern {
                    group_name,
                    regex: Regex::new(&pattern).unwrap(),
                }),
                RawRule::Region {
                    start,
                    end,
                    skip,
                    rules: nested,
                } => rules.push(Rule::Region {
                    group_name,
                    start: Regex::new(&start).unwrap(),
                    end: Regex::new(&end).unwrap(),
                    skip: skip.map(|s| Regex::new(&s).unwrap()),
                    rules: Self::to_rules(nested),
                }),
            }
        }
        rules
    }
}

fn find_end(line: &str, mut pos: usize, end: &Regex, skip: Option<&Regex>) -> Option<usize> {
    loop {
        let end_match = end.find_at(line, pos)?;
        if let Some(skip) = skip
            && let Some(skip_match) = skip.find_at(line, pos)
            && skip_match.start() < end_match.start()
        {
            pos = skip_match.end();
        } else {
            return Some(end_match.end());
        }
    }
}

fn apply_patterns<'a>(
    line: &str,
    highlights: &mut Vec<Option<&'a str>>,
    rules: &'a Vec<Rule>,
    start: usize,
    end: usize,
) {
    let line_slice = &line[start..end];
    for rule in rules {
        if let Rule::Pattern { regex, group_name } = rule {
            let matches = regex.find_iter(line_slice);
            for regex_match in matches {
                let match_start = regex_match.start() + start;
                let match_end = regex_match.end() + start;
                // regex matches give byte positions so we have to convert them
                let char_start = line[..match_start].chars().count();
                let char_end = line[..match_end].chars().count();
                highlights[char_start..char_end].fill(Some(group_name));
            }
        }
    }
}
