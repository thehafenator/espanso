/*
 * This file is part of espanso.
 *
 * Copyright (C) 2019-2021 Federico Terzi
 *
 * espanso is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * espanso is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with espanso.  If not, see <https://www.gnu.org/licenses/>.
 */

use crate::{
    counter::next_id,
    error::{ErrorRecord, NonFatalErrorSet},
    matches::{
        group::MatchGroup,
        Match, MatchCause, MatchEffect, Params, TextEffect, TextFormat, TextInjectMode,
        TriggerCause, Value, Variable,
    },
};
use anyhow::{Context, Result};

use super::Importer;

mod parse;
use parse::{ActionType, AhkMatch, AhkParser, TriggerType};

pub struct AHKImporter {}

impl AHKImporter {
    pub fn new() -> Self {
        Self {}
    }
}

impl Importer for AHKImporter {
    fn is_supported(&self, extension: &str) -> bool {
        extension == "ahk"
    }

    fn load_group(
        &self,
        path: &std::path::Path,
    ) -> Result<(MatchGroup, Option<NonFatalErrorSet>)> {
        let mut parser = AhkParser::new();
        let ahk_matches = parser
            .parse_file(path)
            .map_err(|e| anyhow::anyhow!("{}", e))
            .context("failed to parse AHK match group")?;

        let mut matches = Vec::new();
        let mut non_fatal_errors = Vec::new();

        for ahk_match in ahk_matches {
            match convert_ahk_match_to_espanso(ahk_match) {
                Ok(espanso_match) => matches.push(espanso_match),
                Err(err) => non_fatal_errors.push(ErrorRecord::error(err)),
            }
        }

        let non_fatal_error_set = if non_fatal_errors.is_empty() {
            None
        } else {
            Some(NonFatalErrorSet::new(path, non_fatal_errors))
        };

        Ok((
            MatchGroup {
                imports: Vec::new(), // AHK files don't support imports (yet)
                global_vars: Vec::new(),
                matches,
            },
            non_fatal_error_set,
        ))
    }
}

fn convert_ahk_match_to_espanso(ahk_match: AhkMatch) -> Result<Match> {
    let cause = match ahk_match.trigger_type {
        TriggerType::Word => MatchCause::Trigger(TriggerCause {
            triggers: vec![ahk_match.trigger.clone()],
            left_word: true,
            right_word: true,
            ..Default::default()
        }),
        TriggerType::Immediate => MatchCause::Trigger(TriggerCause {
            triggers: vec![ahk_match.trigger.clone()],
            left_word: false,
            right_word: false,
            ..Default::default()
        }),
        TriggerType::Command => MatchCause::Trigger(TriggerCause {
            triggers: vec![ahk_match.trigger.clone()],
            left_word: true,
            right_word: true,
            ..Default::default()
        }),
    };

    let effect = match ahk_match.action {
        ActionType::Replace(text) => MatchEffect::Text(TextEffect {
            replace: text,
            vars: Vec::new(),
            format: TextFormat::Plain,
            force_mode: Some(TextInjectMode::Clipboard), // Always use clipboard as per requirements
        }),
        ActionType::Run(url) => {
            // Create a shell variable that opens the URL with xdg-open
            let mut params = Params::new();
            params.insert(
                "cmd".to_string(),
                Value::String(format!("xdg-open '{}' && echo ''", url)),
            );

            let var = Variable {
                id: next_id(),
                name: "output".to_string(),
                var_type: "shell".to_string(),
                params,
                inject_vars: true,
                depends_on: Vec::new(),
            };

            MatchEffect::Text(TextEffect {
                replace: "{{output}}".to_string(),
                vars: vec![var],
                format: TextFormat::Plain,
                force_mode: Some(TextInjectMode::Clipboard),
            })
        }
        ActionType::Shell(cmd) => {
            // Create a shell variable that executes the command
            let mut params = Params::new();
            params.insert("cmd".to_string(), Value::String(cmd));

            let var = Variable {
                id: next_id(),
                name: "output".to_string(),
                var_type: "shell".to_string(),
                params,
                inject_vars: true,
                depends_on: Vec::new(),
            };

            MatchEffect::Text(TextEffect {
                replace: "{{output}}".to_string(),
                vars: vec![var],
                format: TextFormat::Plain,
                force_mode: Some(TextInjectMode::Clipboard),
            })
        }
    };

    Ok(Match {
        cause,
        effect,
        label: None,
        id: next_id(),
        search_terms: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::tests::use_test_directory;

    #[test]
    fn importer_is_supported() {
        let importer = AHKImporter::new();
        assert!(importer.is_supported("ahk"));
        assert!(!importer.is_supported("yml"));
        assert!(!importer.is_supported("invalid"));
    }

    #[test]
    fn importer_works_correctly() {
        use_test_directory(|_, match_dir, _| {
            let base_file = match_dir.join("base.ahk");
            std::fs::write(
                &base_file,
                r#"
; Email shortcuts
::.e::myemail@gmail.com
::.work::work@example.com

; Commands
:x:.google::Run("https://www.google.com/")
"#,
            )
            .unwrap();

            let importer = AHKImporter::new();
            let (group, non_fatal_error_set) = importer.load_group(&base_file).unwrap();
            
            assert!(non_fatal_error_set.is_none());
            assert_eq!(group.matches.len(), 3);
            assert_eq!(group.imports.len(), 0);
            assert_eq!(group.global_vars.len(), 0);
        });
    }

    #[test]
    fn importer_handles_invalid_syntax() {
        use_test_directory(|_, match_dir, _| {
            let base_file = match_dir.join("base.ahk");
            std::fs::write(
                &base_file,
                r"
this is not valid AHK syntax
      ",
            )
            .unwrap();

            let importer = AHKImporter::new();
            assert!(importer.load_group(&base_file).is_err());
        });
    }
}