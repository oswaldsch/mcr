use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;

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
struct RawSyntax {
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
    pub fn load() -> Self {
        let raw: RawSyntax = serde_saphyr::from_str(include_str!("../syntax/rust.yaml")).unwrap();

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
