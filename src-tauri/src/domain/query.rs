//! Small common Boolean grammar; provider-specific field syntax is intentionally rejected.
#[derive(Clone, Debug, PartialEq)]
enum Token {
    Term(String),
    And,
    Or,
    Not,
    Left,
    Right,
}
#[derive(Debug)]
enum Expr {
    Term(String),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
}
impl Expr {
    fn render(&self) -> String {
        match self {
            Self::Term(t) => format!("\"{t}\""),
            Self::Not(e) => format!("NOT ({})", e.render()),
            Self::And(a, b) => format!("({} AND {})", a.render(), b.render()),
            Self::Or(a, b) => format!("({} OR {})", a.render(), b.render()),
        }
    }
}
struct Parser {
    tokens: Vec<Token>,
    at: usize,
}
impl Parser {
    fn or(&mut self) -> Result<Expr, String> {
        let mut left = self.and()?;
        while self.tokens.get(self.at) == Some(&Token::Or) {
            self.at += 1;
            left = Expr::Or(Box::new(left), Box::new(self.and()?));
        }
        Ok(left)
    }
    fn and(&mut self) -> Result<Expr, String> {
        let mut left = self.unary()?;
        loop {
            match self.tokens.get(self.at) {
                Some(Token::And) => {
                    self.at += 1;
                }
                Some(Token::Term(_) | Token::Left | Token::Not) => {} // implicit AND
                _ => break,
            }
            left = Expr::And(Box::new(left), Box::new(self.unary()?));
        }
        Ok(left)
    }
    fn unary(&mut self) -> Result<Expr, String> {
        let token = self
            .tokens
            .get(self.at)
            .cloned()
            .ok_or("Incomplete Boolean expression.")?;
        self.at += 1;
        match token {
            Token::Term(t) => Ok(Expr::Term(t)),
            Token::Not => Ok(Expr::Not(Box::new(self.unary()?))),
            Token::Left => {
                let expr = self.or()?;
                if self.tokens.get(self.at) != Some(&Token::Right) {
                    return Err("Unbalanced Boolean parentheses.".into());
                }
                self.at += 1;
                Ok(expr)
            }
            _ => Err("Expected a word, quoted phrase or parenthesized expression.".into()),
        }
    }
}
pub fn boolean_query(text: &str) -> Result<Option<String>, String> {
    if crate::domain::normalize_doi(text).is_some() {
        return Ok(None);
    }
    if text.contains([':', '\\', '*', '~', '{', '}', '[', ']']) {
        return Err("Use words, quoted phrases, AND, OR, NOT and parentheses. Provider-specific fields and wildcards are not supported.".into());
    }
    let mut chars = text.chars().peekable();
    let mut tokens = vec![];
    let mut explicit = false;
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        let token = match c {
            '(' => {
                explicit = true;
                Token::Left
            }
            ')' => {
                explicit = true;
                Token::Right
            }
            '"' => {
                explicit = true;
                let mut term = String::new();
                let mut closed = false;
                for c in chars.by_ref() {
                    if c == '"' {
                        closed = true;
                        break;
                    }
                    term.push(c);
                }
                if !closed || term.trim().is_empty() {
                    return Err("Close each quoted phrase and provide at least one word.".into());
                }
                Token::Term(term)
            }
            _ => {
                let mut term = c.to_string();
                while let Some(&c) = chars.peek() {
                    if c.is_whitespace() || ['(', ')', '"'].contains(&c) {
                        break;
                    }
                    term.push(c);
                    chars.next();
                }
                match term.as_str() {
                    "AND" => {
                        explicit = true;
                        Token::And
                    }
                    "OR" => {
                        explicit = true;
                        Token::Or
                    }
                    "NOT" => {
                        explicit = true;
                        Token::Not
                    }
                    _ => Token::Term(term),
                }
            }
        };
        tokens.push(token);
        if tokens.len() > 128 {
            return Err("Use at most 128 Boolean tokens.".into());
        }
    }
    if !explicit {
        return Ok(None);
    }
    let mut parser = Parser { tokens, at: 0 };
    let expression = parser.or()?;
    if parser.at != parser.tokens.len() {
        return Err("Unexpected closing parenthesis or Boolean operator.".into());
    }
    // Pure exclusions are too broad and differ across provider indexes.
    fn positive(e: &Expr) -> bool {
        match e {
            Expr::Term(_) => true,
            Expr::Not(_) => false,
            Expr::And(a, b) | Expr::Or(a, b) => positive(a) || positive(b),
        }
    }
    if !positive(&expression) {
        return Err("Include a positive search term before exclusions.".into());
    }
    Ok(Some(expression.render()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn common_boolean_grammar_is_explicit_and_bounded() {
        assert_eq!(
            boolean_query("forest OR soil AND NOT water")
                .unwrap()
                .as_deref(),
            Some("(\"forest\" OR (\"soil\" AND NOT (\"water\")))")
        );
        assert_eq!(boolean_query("climate change").unwrap(), None);
        for q in [
            "forest AND",
            "(forest OR soil",
            "\"unfinished",
            "NOT forest",
            "TITLE:forest",
            "forest OR )",
        ] {
            assert!(boolean_query(q).is_err(), "{q}");
        }
        assert!(boolean_query("\"climate change\" AND (forest OR soil)")
            .unwrap()
            .is_some());
    }
}
