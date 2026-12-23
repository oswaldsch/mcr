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

    pub fn highlight(&self, line: &str) -> Vec<Option<&str>> {
        let mut highlights: Vec<Option<&str>> = vec![None; line.chars().count()];

        for rule in &self.rules {
            if let Rule::Pattern { group_name, regex } = rule {
                let matches = regex.find_iter(line);
                for reg_match in matches {
                    // regex matches give byte positions so we have to convert them
                    let char_start = line[..reg_match.start()].chars().count();
                    let char_end = line[..reg_match.end()].chars().count();
                    highlights[char_start..char_end].fill(Some(group_name.as_str()));
                }
            }
        }

        let mut pos = 0;
        loop {
            let mut earliest_match: Option<(regex::Match, &Regex, &str)> = None;
            for rule in &self.rules {
                if let Rule::Region {
                    group_name,
                    start,
                    end,
                    ..
                } = rule
                    && let Some(match_) = start.find_at(line, pos)
                    && earliest_match.is_none_or(|x| match_.start() < x.0.start())
                {
                    earliest_match = Some((match_, end, group_name));
                }
            }
            let Some(earliest_match) = earliest_match else {
                break;
            };

            let reg_match = earliest_match.0;
            let reg_end = earliest_match.1.find_at(line, reg_match.end());
            let region_end = reg_end.map_or(line.len(), |x| x.end());

            let char_start = line[..reg_match.start()].chars().count();
            let char_end = line[..region_end].chars().count();
            highlights[char_start..char_end].fill(Some(earliest_match.2));
            pos = region_end;
        }

        highlights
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
