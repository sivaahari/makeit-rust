#[derive(Debug, Clone)]
pub struct CalcResult {
    pub display: String,
    pub details: String,
}

pub fn try_eval(query: &str) -> Option<CalcResult> {
    let trimmed = query.trim();
    let expr = if let Some(rest) = trimmed.strip_prefix('=') {
        rest.trim()
    } else {
        // Auto-evaluate only if it contains a math operator or hex/bin prefix
        let has_op = trimmed.contains(['+', '-', '*', '/', '^', '%', '(', ')'])
            || trimmed.starts_with("0x")
            || trimmed.starts_with("0b");
        if !has_op {
            return None;
        }
        trimmed
    };

    if expr.is_empty() {
        return None;
    }

    let tokens = tokenize(expr).ok()?;
    let mut parser = Parser { tokens, pos: 0 };
    let val = parser.parse_expr().ok()?;
    if parser.pos != parser.tokens.len() || !val.is_finite() {
        return None;
    }

    let display = if (val - val.round()).abs() < 1e-10 && val.abs() < 1e15 {
        format!("{}", val.round() as i64)
    } else {
        format!("{:.6}", val)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    };

    let details = if (val - val.round()).abs() < 1e-10 && val.abs() < (i64::MAX as f64) {
        let iv = val.round() as i64;
        format!("DEC: {iv}   |   HEX: 0x{iv:X}   |   BIN: 0b{iv:b}")
    } else {
        format!("FLOAT: {display}")
    };

    Some(CalcResult { display, details })
}

#[derive(Debug, Clone)]
enum Tok {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
}

fn tokenize(s: &str) -> Result<Vec<Tok>, ()> {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();

    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'0' && i + 2 < bytes.len() && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
            let start = i + 2;
            i = start;
            while i < bytes.len() && bytes[i].is_ascii_hexdigit() {
                i += 1;
            }
            let v = i64::from_str_radix(&s[start..i], 16).map_err(|_| ())?;
            out.push(Tok::Num(v as f64));
            continue;
        }
        if b == b'0' && i + 2 < bytes.len() && (bytes[i + 1] == b'b' || bytes[i + 1] == b'B') {
            let start = i + 2;
            i = start;
            while i < bytes.len() && (bytes[i] == b'0' || bytes[i] == b'1') {
                i += 1;
            }
            let v = i64::from_str_radix(&s[start..i], 2).map_err(|_| ())?;
            out.push(Tok::Num(v as f64));
            continue;
        }
        if b.is_ascii_digit() || b == b'.' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            let v: f64 = s[start..i].parse().map_err(|_| ())?;
            out.push(Tok::Num(v));
            continue;
        }
        if b.is_ascii_alphabetic() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            out.push(Tok::Ident(s[start..i].to_ascii_lowercase()));
            continue;
        }
        let tok = match b {
            b'+' => Tok::Plus,
            b'-' => Tok::Minus,
            b'*' => Tok::Star,
            b'/' => Tok::Slash,
            b'%' => Tok::Percent,
            b'^' => Tok::Caret,
            b'(' => Tok::LParen,
            b')' => Tok::RParen,
            _ => return Err(()),
        };
        out.push(tok);
        i += 1;
    }
    Ok(out)
}

struct Parser {
    tokens: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.tokens.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Result<f64, ()> {
        let mut lhs = self.parse_term()?;
        while let Some(t) = self.peek() {
            match t {
                Tok::Plus => {
                    self.next();
                    lhs += self.parse_term()?;
                }
                Tok::Minus => {
                    self.next();
                    lhs -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_term(&mut self) -> Result<f64, ()> {
        let mut lhs = self.parse_power()?;
        while let Some(t) = self.peek() {
            match t {
                Tok::Star => {
                    self.next();
                    lhs *= self.parse_power()?;
                }
                Tok::Slash => {
                    self.next();
                    let rhs = self.parse_power()?;
                    if rhs == 0.0 {
                        return Err(());
                    }
                    lhs /= rhs;
                }
                Tok::Percent => {
                    self.next();
                    let rhs = self.parse_power()?;
                    if rhs == 0.0 {
                        return Err(());
                    }
                    lhs %= rhs;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_power(&mut self) -> Result<f64, ()> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Some(Tok::Caret)) {
            self.next();
            let exp = self.parse_power()?;
            Ok(base.powf(exp))
        } else {
            Ok(base)
        }
    }

    fn parse_unary(&mut self) -> Result<f64, ()> {
        match self.peek() {
            Some(Tok::Minus) => {
                self.next();
                Ok(-self.parse_unary()?)
            }
            Some(Tok::Plus) => {
                self.next();
                self.parse_unary()
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<f64, ()> {
        match self.next() {
            Some(Tok::Num(n)) => Ok(n),
            Some(Tok::LParen) => {
                let v = self.parse_expr()?;
                if !matches!(self.next(), Some(Tok::RParen)) {
                    return Err(());
                }
                Ok(v)
            }
            Some(Tok::Ident(name)) => {
                if name == "pi" {
                    return Ok(std::f64::consts::PI);
                }
                if name == "e" {
                    return Ok(std::f64::consts::E);
                }
                if !matches!(self.next(), Some(Tok::LParen)) {
                    return Err(());
                }
                let arg = self.parse_expr()?;
                if !matches!(self.next(), Some(Tok::RParen)) {
                    return Err(());
                }
                match name.as_str() {
                    "sqrt" => Ok(arg.sqrt()),
                    "abs" => Ok(arg.abs()),
                    "sin" => Ok(arg.sin()),
                    "cos" => Ok(arg.cos()),
                    "ln" => Ok(arg.ln()),
                    "log" => Ok(arg.log10()),
                    _ => Err(()),
                }
            }
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_math_and_hex() {
        assert_eq!(try_eval("= 2^10 + 24").unwrap().display, "1048");
        assert_eq!(try_eval("0xff + 1").unwrap().display, "256");
        assert!(try_eval("notepad").is_none());
    }
}
