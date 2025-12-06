// AHK Parser for espanso
// This module parses AutoHotkey v2 syntax files and converts them to espanso match format

use std::fs;
use std::path::Path;
use regex::Regex;

#[derive(Debug, Clone, PartialEq)]
pub enum TriggerType {
    Word,           // :: (with word boundary)
    Immediate,      // :*: (no word boundary)
    Command,        // :x: (executes a command)
}

#[derive(Debug, Clone)]
pub enum ActionType {
    Replace(String),
    Run(String),
    Shell(String),
}

#[derive(Debug, Clone)]
pub struct AhkMatch {
    pub trigger: String,
    pub trigger_type: TriggerType,
    pub action: ActionType,
}

pub struct AhkParser {
    line_number: usize,
}

impl AhkParser {
    pub fn new() -> Self {
        Self { line_number: 0 }
    }

    /// Parse an AHK file and return a list of matches
    pub fn parse_file(&mut self, path: &Path) -> Result<Vec<AhkMatch>, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read file: {}", e))?;
        
        self.parse_content(&content)
    }

    /// Parse AHK content string
    pub fn parse_content(&mut self, content: &str) -> Result<Vec<AhkMatch>, String> {
        let mut matches = Vec::new();
        self.line_number = 0;

        for line in content.lines() {
            self.line_number += 1;
            let trimmed = line.trim();

            // Skip empty lines and comments
            if trimmed.is_empty() || trimmed.starts_with(';') {
                continue;
            }

            match self.parse_line(trimmed) {
                Ok(Some(m)) => matches.push(m),
                Ok(None) => continue,
                Err(e) => return Err(format!("Line {}: {}", self.line_number, e)),
            }
        }

        Ok(matches)
    }

    /// Parse a single line of AHK syntax
    fn parse_line(&self, line: &str) -> Result<Option<AhkMatch>, String> {
        // Regex patterns for different hotstring types
        let word_pattern = Regex::new(r"^::([^:]+)::(.+)$").unwrap();
        let immediate_pattern = Regex::new(r"^:\*:([^:]+)::(.+)$").unwrap();
        let command_pattern = Regex::new(r#"^:x:([^:]+)::(Run|Shell)\("([^"]+)"\)$"#).unwrap();
        // Try to match command pattern first (most specific)
        if let Some(caps) = command_pattern.captures(line) {
            let trigger = caps.get(1).unwrap().as_str().to_string();
            let command_type = caps.get(2).unwrap().as_str();
            let argument = caps.get(3).unwrap().as_str().to_string();

            let action = match command_type {
                "Run" => ActionType::Run(argument),
                "Shell" => ActionType::Shell(argument),
                _ => return Err(format!("Unknown command type: {}", command_type)),
            };

            return Ok(Some(AhkMatch {
                trigger,
                trigger_type: TriggerType::Command,
                action,
            }));
        }

        // Try immediate pattern
        if let Some(caps) = immediate_pattern.captures(line) {
            let trigger = caps.get(1).unwrap().as_str().to_string();
            let replacement = caps.get(2).unwrap().as_str().to_string();

            return Ok(Some(AhkMatch {
                trigger,
                trigger_type: TriggerType::Immediate,
                action: ActionType::Replace(replacement),
            }));
        }

        // Try word pattern
        if let Some(caps) = word_pattern.captures(line) {
            let trigger = caps.get(1).unwrap().as_str().to_string();
            let replacement = caps.get(2).unwrap().as_str().to_string();

            return Ok(Some(AhkMatch {
                trigger,
                trigger_type: TriggerType::Word,
                action: ActionType::Replace(replacement),
            }));
        }

        // If no pattern matched, return error
        Err(format!("Invalid syntax: {}", line))
    }
}

/// Convert AhkMatch to espanso YAML-like representation (for testing)
impl AhkMatch {
    pub fn to_espanso_yaml(&self) -> String {
        match &self.action {
            ActionType::Replace(text) => {
                let word = match self.trigger_type {
                    TriggerType::Word => "true",
                    TriggerType::Immediate => "false",
                    TriggerType::Command => "true",
                };
                format!(
                    "- trigger: \"{}\"\n  replace: \"{}\"\n  word: {}",
                    self.trigger, text, word
                )
            }
            ActionType::Run(url) => {
                format!(
                    "- trigger: \"{}\"\n  replace: \"{{{{output}}}}\"\n  word: true\n  vars:\n    - name: output\n      type: shell\n      params:\n        cmd: \"xdg-open '{}' && echo ''\"",
                    self.trigger, url
                )
            }
            ActionType::Shell(cmd) => {
                format!(
                    "- trigger: \"{}\"\n  replace: \"{{{{output}}}}\"\n  word: true\n  vars:\n    - name: output\n      type: shell\n      params:\n        cmd: \"{}\"",
                    self.trigger, cmd
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_replacement() {
        let mut parser = AhkParser::new();
        let content = "::.e::myemail@gmail.com";
        let matches = parser.parse_content(content).unwrap();
        
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].trigger, ".e");
        assert_eq!(matches[0].trigger_type, TriggerType::Word);
        match &matches[0].action {
            ActionType::Replace(text) => assert_eq!(text, "myemail@gmail.com"),
            _ => panic!("Expected Replace action"),
        }
    }

    #[test]
    fn test_parse_immediate_trigger() {
        let mut parser = AhkParser::new();
        let content = ":*:.sig::Best regards";
        let matches = parser.parse_content(content).unwrap();
        
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].trigger, ".sig");
        assert_eq!(matches[0].trigger_type, TriggerType::Immediate);
    }

    #[test]
    fn test_parse_run_command() {
        let mut parser = AhkParser::new();
        let content = r#":x:.google::Run("https://www.google.com/")"#;
        let matches = parser.parse_content(content).unwrap();
        
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].trigger, ".google");
        assert_eq!(matches[0].trigger_type, TriggerType::Command);
        match &matches[0].action {
            ActionType::Run(url) => assert_eq!(url, "https://www.google.com/"),
            _ => panic!("Expected Run action"),
        }
    }

    #[test]
    fn test_parse_shell_command() {
        let mut parser = AhkParser::new();
        let content = r#":x:.hotstrings::Shell("code /path/to/file")"#;
        let matches = parser.parse_content(content).unwrap();
        
        assert_eq!(matches.len(), 1);
        match &matches[0].action {
            ActionType::Shell(cmd) => assert_eq!(cmd, "code /path/to/file"),
            _ => panic!("Expected Shell action"),
        }
    }

    #[test]
    fn test_parse_with_comments() {
        let mut parser = AhkParser::new();
        let content = r#"
; This is a comment
::.e::myemail@gmail.com
; Another comment
::.work::work@example.com
"#;
        let matches = parser.parse_content(content).unwrap();
        
        assert_eq!(matches.len(), 2);
    }

    #[test]
    fn test_invalid_syntax() {
        let mut parser = AhkParser::new();
        let content = "this is not valid AHK syntax";
        let result = parser.parse_content(content);
        
        assert!(result.is_err());
    }
}

// Example main function to demonstrate usage
#[cfg(not(test))]
fn main() {
    let mut parser = AhkParser::new();
    
    let example = r#"
; Email shortcuts
::.e::myemail@gmail.com
::.work::workaddress@company.com

; Common phrases
::.ty::Thank you for your email
:*:.sig::Best regards

; Commands
:x:.google::Run("https://www.google.com/")
:x:.hotstrings::Shell("code --enable-features=UseOzonePlatform --ozone-platform=wayland '/home/michael/.config/espanso/match/base.ahk'")
"#;

    match parser.parse_content(example) {
        Ok(matches) => {
            println!("Successfully parsed {} matches:\n", matches.len());
            for (i, m) in matches.iter().enumerate() {
                println!("Match {}:", i + 1);
                println!("  Trigger: {}", m.trigger);
                println!("  Type: {:?}", m.trigger_type);
                println!("  Action: {:?}", m.action);
                println!("\nEspanso YAML equivalent:");
                println!("{}\n", m.to_espanso_yaml());
            }
        }
        Err(e) => eprintln!("Parse error: {}", e),
    }
}