use std::str::FromStr;

#[derive(Debug)]
pub enum TokenizingError {
    EmptyInput,
    UnmatchedQuote,
}

pub struct Tokens(Vec<String>);

pub struct Args(pub Vec<String>);

impl FromStr for Tokens {
    type Err = TokenizingError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.trim().is_empty() {
            Err(TokenizingError::EmptyInput)?;
        }
        let mut tokens = Vec::new();
        let mut buffer = String::new();
        let mut in_quotes = false;

        for char in s.chars() {
            if !in_quotes && char.is_whitespace() {
                let trimmed = buffer.trim();
                if trimmed.is_empty() {
                    continue;
                }

                tokens.push(expand(&buffer));
                buffer.clear();
                continue;
            }

            if char == '"' && !in_quotes {
                in_quotes = true;
                continue;
            }

            if char == '"' && in_quotes {
                in_quotes = false;
                continue;
            }

            buffer.push(char);
        }

        if in_quotes {
            Err(TokenizingError::UnmatchedQuote)?;
        }

        if !buffer.is_empty() {
            tokens.push(buffer);
        }

        Ok(Self(tokens))
    }
}

impl Tokens {
    pub fn command(&self) -> &str {
        self.0[0].as_str()
    }

    pub fn into_args(self) -> Args {
        if self.0.len() == 1 {
            return Args(Vec::new());
        }
        if self.is_background_process() {
            return Args(self.0[1..self.0.len() - 1].to_vec());
        }
        Args(self.0[1..].to_vec())
    }

    pub fn is_background_process(&self) -> bool {
        self.0.last().is_some_and(|item| item.contains('&'))
    }
}

fn expand(str: &str) -> String {
    let mut string_buffer = String::new();
    let mut var_name_buffer = String::new();
    let mut expand_mode = false;
    for char in str.chars() {
        if char == '$' {
            expand_mode = true;
            continue;
        }
        if !char.is_alphanumeric() && char != '_' && expand_mode {
            string_buffer.push_str(&get_env_var(&var_name_buffer));
            var_name_buffer.clear();
            expand_mode = false;
        }
        if expand_mode {
            var_name_buffer.push(char);
        } else {
            string_buffer.push(char);
        }
    }

    if expand_mode {
        string_buffer.push_str(&get_env_var(&var_name_buffer));
        var_name_buffer.clear();
    }

    string_buffer
}

fn get_env_var(var_name: &str) -> String {
    std::env::var(var_name).unwrap_or_default()
}

#[cfg(test)]
mod test {
    use crate::tokenizer::{Tokens, expand};

    #[test]
    fn test_tokenizing() {
        const INPUT_1: &str = "this is a normal string";
        const INPUT_2: &str = r#"this "has quotes""#;
        const INPUT_3: &str = r#"this "has an unmatched quote"#;
        const INPUT_4: &str = "separated     by     multiple        whitespaces";
        const INPUT_5: &str = "background processes have a & suffix &";

        let tokens: Tokens = INPUT_1.parse().unwrap();
        assert_eq!(tokens.0, vec!["this", "is", "a", "normal", "string"]);

        let tokens: Tokens = INPUT_2.parse().unwrap();
        assert_eq!(tokens.0, vec!["this", "has quotes"]);

        let tokens = INPUT_3.parse::<Tokens>();
        assert!(tokens.is_err());

        let tokens: Tokens = INPUT_4.parse().unwrap();
        assert_eq!(tokens.0, vec!["separated", "by", "multiple", "whitespaces"]);

        let tokens: Tokens = INPUT_5.parse().unwrap();
        assert!(tokens.is_background_process());
        assert_eq!(
            tokens.into_args().0,
            vec!["processes", "have", "a", "&", "suffix"]
        );
    }

    #[test]
    fn test_variable_expansion() {
        const INPUT_1: &str = "a $NON_EXISTENT_VAR normal string";
        const INPUT_2: &str = "No variables";
        const INPUT_3: &str = "my cargo is $CARGO";

        let expanded = expand(INPUT_1);
        assert_eq!(expanded, "a  normal string");

        let expanded = expand(INPUT_2);
        assert_eq!(expanded, INPUT_2, "No variables to expand");

        let expanded = expand(INPUT_3);
        assert_eq!(expanded, format!("my cargo is {}", env!("CARGO")));
    }
}
