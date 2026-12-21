use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub commands: Vec<Command>,
}
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("entrada vazia")]
    Empty,
    #[error("operador não suportado: {0}")]
    Unsupported(String),
    #[error("aspas não fechadas")]
    UnterminatedQuote,
}

pub fn parse(input: &str) -> Result<Program, ParseError> {
    let mut commands = Vec::new();
    let mut words = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    for c in input.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => current.push(c),
            None => match c {
                '\'' | '"' => quote = Some(c),
                ';' => {
                    if !current.is_empty() {
                        words.push(std::mem::take(&mut current));
                    }
                    if !words.is_empty() {
                        commands.push(Command {
                            name: words.remove(0),
                            args: std::mem::take(&mut words),
                        });
                    }
                }
                '|' | '&' | '>' | '<' => {
                    return Err(ParseError::Unsupported(c.to_string()));
                }
                c if c.is_whitespace() => {
                    if !current.is_empty() {
                        words.push(std::mem::take(&mut current));
                    }
                }
                _ => current.push(c),
            },
        }
    }
    if quote.is_some() {
        return Err(ParseError::UnterminatedQuote);
    }
    if !current.is_empty() {
        words.push(current);
    }
    if !words.is_empty() {
        commands.push(Command {
            name: words.remove(0),
            args: words,
        });
    }
    if commands.is_empty() {
        Err(ParseError::Empty)
    } else {
        Ok(Program { commands })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_quotes_and_sequence() {
        let p = parse("echo 'hello world'; version").unwrap();
        assert_eq!(p.commands[0].args, vec!["hello world"]);
        assert_eq!(p.commands[1].name, "version");
    }
    #[test]
    fn rejects_shell_operators() {
        assert_eq!(
            parse("echo x && whoami"),
            Err(ParseError::Unsupported("&".into()))
        );
    }
}
