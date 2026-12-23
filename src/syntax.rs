use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;

struct Rule {
    group_name: String,
    regex: Regex,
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

        let mut rules = Vec::new();
        for (group_name, rule) in raw.rules.into_iter().flatten() {
            match rule {
                RawRule::Pattern(pattern) => rules.push(Rule {
                    group_name,
                    regex: Regex::new(&pattern).unwrap(),
                }),
                RawRule::Region { .. } => {} // TODO: regions
            }
        }

        Syntax { rules }
    }

    pub fn highlight(&self, line: &str) -> Vec<Option<&str>> {
        let mut highlights: Vec<Option<&str>> = vec![None; line.chars().count()];

        for rule in &self.rules {
            let matches = rule.regex.find_iter(line);
            for reg_match in matches {
                // regex matches give byte positions so we have to convert them
                let char_start = line[..reg_match.start()].chars().count();
                let char_end = line[..reg_match.end()].chars().count();
                highlights[char_start..char_end].fill(Some(rule.group_name.as_str()));
            }
        }

        highlights
    }
}
