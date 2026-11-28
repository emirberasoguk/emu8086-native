//! Full-precedence 8086 expression evaluator and address parsers.

pub fn parse_hex_u16(s: &str) -> Option<u16> {
    let t = s
        .trim()
        .trim_start_matches("0x")
        .trim_start_matches("0X")
        .trim_end_matches('h')
        .trim_end_matches('H');
    u16::from_str_radix(t, 16).ok()
}

pub fn parse_seg_off(s: &str) -> Option<(u16, u16)> {
    let mut parts = s.trim().split(':');
    let seg = parse_hex_u16(parts.next()?)?;
    let off = parse_hex_u16(parts.next()?)?;
    Some((seg, off))
}

pub fn parse_number(raw: &str) -> Option<i64> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    if t.len() == 3 && t.starts_with('\'') && t.ends_with('\'') {
        return Some(t.as_bytes()[1] as i64);
    }
    if let Some(rest) = t.strip_prefix('-') {
        return parse_number(rest).map(|v| -v);
    }
    if let Some(rest) = t.strip_prefix('+') {
        return parse_number(rest);
    }
    if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return i64::from_str_radix(h, 16).ok();
    }
    if let Some(b) = t.strip_prefix("0b").or_else(|| t.strip_prefix("0B")) {
        return i64::from_str_radix(b, 2).ok();
    }
    if let Some(o) = t.strip_prefix("0o").or_else(|| t.strip_prefix("0O")) {
        return i64::from_str_radix(o, 8).ok();
    }
    if let Some(h) = t.strip_suffix('h').or_else(|| t.strip_suffix('H')) {
        return i64::from_str_radix(h, 16).ok();
    }
    if let Some(b) = t.strip_suffix('b').or_else(|| t.strip_suffix('B')) {
        return i64::from_str_radix(b, 2).ok();
    }
    if let Some(o) = t.strip_suffix('o').or_else(|| t.strip_suffix('O')) {
        return i64::from_str_radix(o, 8).ok();
    }
    t.parse::<i64>().ok()
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(i64),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Shl,
    Shr,
    Amp,
    Pipe,
    Caret,
    Tilde,
    LParen,
    RParen,
}

fn tokenize(s: &str) -> Result<Vec<Tok>, String> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'\'' && i + 2 < bytes.len() && bytes[i + 2] == b'\'' {
            out.push(Tok::Num(bytes[i + 1] as i64));
            i += 3;
            continue;
        }
        if b == b'<' && i + 1 < bytes.len() && bytes[i + 1] == b'<' {
            out.push(Tok::Shl);
            i += 2;
            continue;
        }
        if b == b'>' && i + 1 < bytes.len() && bytes[i + 1] == b'>' {
            out.push(Tok::Shr);
            i += 2;
            continue;
        }
        match b {
            b'+' => { out.push(Tok::Plus); i += 1; }
            b'-' => { out.push(Tok::Minus); i += 1; }
            b'*' => { out.push(Tok::Star); i += 1; }
            b'/' => { out.push(Tok::Slash); i += 1; }
            b'%' => { out.push(Tok::Percent); i += 1; }
            b'&' => { out.push(Tok::Amp); i += 1; }
            b'|' => { out.push(Tok::Pipe); i += 1; }
            b'^' => { out.push(Tok::Caret); i += 1; }
            b'~' => { out.push(Tok::Tilde); i += 1; }
            b'(' => { out.push(Tok::LParen); i += 1; }
            b')' => { out.push(Tok::RParen); i += 1; }
            _ if b.is_ascii_alphanumeric() => {
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let word = &s[start..i];
                let up = word.to_ascii_uppercase();
                match up.as_str() {
                    "AND" => out.push(Tok::Amp),
                    "OR" => out.push(Tok::Pipe),
                    "XOR" => out.push(Tok::Caret),
                    "NOT" => out.push(Tok::Tilde),
                    "SHL" => out.push(Tok::Shl),
                    "SHR" => out.push(Tok::Shr),
                    "MOD" => out.push(Tok::Percent),
                    _ => {
                        let clean = word.replace('_', "");
                        let n = parse_number(&clean)
                            .ok_or_else(|| format!("Invalid literal '{}'", word))?;
                        out.push(Tok::Num(n));
                    }
                }
            }
            _ => return Err(format!("Unexpected character '{}'", b as char)),
        }
    }
    Ok(out)
}

struct Parser<'a> {
    toks: &'a [Tok],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn parse_bitor(&mut self) -> Result<i64, String> {
        let mut v = self.parse_bitxor()?;
        while self.peek() == Some(&Tok::Pipe) {
            self.pos += 1;
            v |= self.parse_bitxor()?;
        }
        Ok(v)
    }
    fn parse_bitxor(&mut self) -> Result<i64, String> {
        let mut v = self.parse_bitand()?;
        while self.peek() == Some(&Tok::Caret) {
            self.pos += 1;
            v ^= self.parse_bitand()?;
        }
        Ok(v)
    }
    fn parse_bitand(&mut self) -> Result<i64, String> {
        let mut v = self.parse_shift()?;
        while self.peek() == Some(&Tok::Amp) {
            self.pos += 1;
            v &= self.parse_shift()?;
        }
        Ok(v)
    }
    fn parse_shift(&mut self) -> Result<i64, String> {
        let mut v = self.parse_add()?;
        loop {
            match self.peek() {
                Some(Tok::Shl) => {
                    self.pos += 1;
                    let r = self.parse_add()?;
                    v = v.wrapping_shl((r & 63) as u32);
                }
                Some(Tok::Shr) => {
                    self.pos += 1;
                    let r = self.parse_add()?;
                    v = ((v as u64).wrapping_shr((r & 63) as u32)) as i64;
                }
                _ => break,
            }
        }
        Ok(v)
    }
    fn parse_add(&mut self) -> Result<i64, String> {
        let mut v = self.parse_mul()?;
        loop {
            match self.peek() {
                Some(Tok::Plus) => {
                    self.pos += 1;
                    v = v.wrapping_add(self.parse_mul()?);
                }
                Some(Tok::Minus) => {
                    self.pos += 1;
                    v = v.wrapping_sub(self.parse_mul()?);
                }
                _ => break,
            }
        }
        Ok(v)
    }
    fn parse_mul(&mut self) -> Result<i64, String> {
        let mut v = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Tok::Star) => {
                    self.pos += 1;
                    v = v.wrapping_mul(self.parse_unary()?);
                }
                Some(Tok::Slash) => {
                    self.pos += 1;
                    let d = self.parse_unary()?;
                    if d == 0 {
                        return Err("Division by zero".into());
                    }
                    v = v.wrapping_div(d);
                }
                Some(Tok::Percent) => {
                    self.pos += 1;
                    let d = self.parse_unary()?;
                    if d == 0 {
                        return Err("Modulo by zero".into());
                    }
                    v = v.wrapping_rem(d);
                }
                _ => break,
            }
        }
        Ok(v)
    }
    fn parse_unary(&mut self) -> Result<i64, String> {
        match self.peek() {
            Some(Tok::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(Tok::Minus) => {
                self.pos += 1;
                Ok(self.parse_unary()?.wrapping_neg())
            }
            Some(Tok::Tilde) => {
                self.pos += 1;
                Ok(!self.parse_unary()?)
            }
            _ => self.parse_primary(),
        }
    }
    fn parse_primary(&mut self) -> Result<i64, String> {
        match self.peek().cloned() {
            Some(Tok::Num(n)) => {
                self.pos += 1;
                Ok(n)
            }
            Some(Tok::LParen) => {
                self.pos += 1;
                let v = self.parse_bitor()?;
                if self.peek() != Some(&Tok::RParen) {
                    return Err("Missing closing ')'".into());
                }
                self.pos += 1;
                Ok(v)
            }
            _ => Err("Expected number or '('".into()),
        }
    }
}

pub fn eval_expr(expr: &str) -> Result<i64, String> {
    let toks = tokenize(expr)?;
    if toks.is_empty() {
        return Err("Enter an expression".into());
    }
    let mut p = Parser { toks: &toks, pos: 0 };
    let val = p.parse_bitor()?;
    if p.pos != toks.len() {
        return Err("Unexpected trailing tokens".into());
    }
    Ok(val)
}

pub fn format_bin16_grouped(v: u16) -> String {
    let raw = format!("{:016b}", v);
    format!("{} {} {} {}", &raw[0..4], &raw[4..8], &raw[8..12], &raw[12..16])
}

#[cfg(test)]
mod tests {
    use super::eval_expr;

    #[test]
    fn evaluates_precedence_and_hex() {
        assert_eq!(eval_expr("2 + 3 * 4"), Ok(14));
        assert_eq!(eval_expr("(0x10 + 4) << 1"), Ok(40));
        assert_eq!(eval_expr("100h + 255"), Ok(511));
        assert_eq!(eval_expr("10 / 0"), Err("Division by zero".into()));
    }
}
