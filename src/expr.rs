/// Zero-dependency recursive descent arithmetic expression parser and number formatters.
/// Supports `+`, `-`, `*`, `/`, unary `+`/`-`, parentheses `(...)`, and common fullwidth symbols.

pub fn eval_expr(input: &str) -> Option<f64> {
    let normalized = normalize_input(input);
    if normalized.is_empty() {
        return None;
    }

    let bytes = normalized.as_bytes();
    let mut parser = Parser { bytes, pos: 0 };
    let val = parser.parse_expr()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return None;
    }
    if val.is_finite() {
        Some(if val == 0.0 { 0.0 } else { val })
    } else {
        None
    }
}

/// Returns true if the input contains an arithmetic operator or parenthesis (not just a signed number).
pub fn is_compound_expression(input: &str) -> bool {
    let normalized = normalize_input(input);
    let trimmed = normalized.trim();
    if trimmed.is_empty() {
        return false;
    }
    for (idx, ch) in trimmed.char_indices() {
        match ch {
            '*' | '/' | '(' | ')' => return true,
            '+' | '-' if idx > 0 => return true,
            _ => {}
        }
    }
    false
}

fn normalize_input(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            ',' | '，' | '_' | ' ' | '\t' => {}
            '＋' => out.push('+'),
            '－' | '—' | '–' => out.push('-'),
            '×' | '＊' | 'x' | 'X' => out.push('*'),
            '÷' | '／' => out.push('/'),
            '（' => out.push('('),
            '）' => out.push(')'),
            '。' | '．' => out.push('.'),
            other => out.push(other),
        }
    }
    out
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.pos += 1;
        }
    }

    // expr := term (('+' | '-') term)*
    fn parse_expr(&mut self) -> Option<f64> {
        let mut left = self.parse_term()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some(b'+') => {
                    self.pos += 1;
                    left += self.parse_term()?;
                }
                Some(b'-') => {
                    self.pos += 1;
                    left -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Some(left)
    }

    // term := unary (('*' | '/') unary)*
    fn parse_term(&mut self) -> Option<f64> {
        let mut left = self.parse_unary()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some(b'*') => {
                    self.pos += 1;
                    left *= self.parse_unary()?;
                }
                Some(b'/') => {
                    self.pos += 1;
                    let right = self.parse_unary()?;
                    if right.abs() < 1e-15 {
                        return None;
                    }
                    left /= right;
                }
                _ => break,
            }
        }
        Some(left)
    }

    // unary := ('+' | '-') unary | primary
    fn parse_unary(&mut self) -> Option<f64> {
        self.skip_ws();
        match self.peek() {
            Some(b'+') => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(b'-') => {
                self.pos += 1;
                Some(-self.parse_unary()?)
            }
            _ => self.parse_primary(),
        }
    }

    // primary := '(' expr ')' | number
    fn parse_primary(&mut self) -> Option<f64> {
        self.skip_ws();
        if self.peek() == Some(b'(') {
            self.pos += 1;
            let val = self.parse_expr()?;
            self.skip_ws();
            if self.peek() != Some(b')') {
                return None;
            }
            self.pos += 1;
            return Some(val);
        }
        self.parse_number()
    }

    fn parse_number(&mut self) -> Option<f64> {
        self.skip_ws();
        let start = self.pos;
        let mut saw_digit = false;
        let mut saw_dot = false;

        while let Some(b) = self.peek() {
            if b.is_ascii_digit() {
                saw_digit = true;
                self.pos += 1;
            } else if b == b'.' && !saw_dot {
                saw_dot = true;
                self.pos += 1;
            } else {
                break;
            }
        }

        if !saw_digit {
            return None;
        }

        let slice = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
        slice.parse::<f64>().ok()
    }
}

/// Format an unfocused currency amount for display:
/// - Normal values: 2 decimals with thousand separators (e.g., `1,234.56`)
/// - Very small non-zero values (`< 0.01`): 4 decimals (or 6 if `< 0.0001`)
pub fn format_display(val: f64) -> String {
    if !val.is_finite() {
        return String::new();
    }
    let clean = if val.abs() < 1e-12 { 0.0 } else { val };
    let decimals = pick_decimals(clean);
    let raw = format!("{:.prec$}", clean, prec = decimals);
    add_thousands_sep(&raw)
}

/// Format a pure numeric string suitable for clipboard copy (no thousand separators).
pub fn format_copyable(val: f64) -> String {
    if !val.is_finite() {
        return "0".to_owned();
    }
    let clean = if val.abs() < 1e-12 { 0.0 } else { val };
    let decimals = pick_decimals(clean);
    format!("{:.prec$}", clean, prec = decimals)
}

/// Format a clean editable number without thousand separators and trimming redundant trailing zeros.
pub fn format_editable(val: f64) -> String {
    if !val.is_finite() {
        return String::new();
    }
    let clean = if val.abs() < 1e-12 { 0.0 } else { val };
    let decimals = pick_decimals(clean);
    let s = format!("{:.prec$}", clean, prec = decimals);
    trim_trailing_zeros(s)
}

/// Format a live unit exchange rate (e.g., `1 USD = 7.2450 CNY`).
pub fn format_unit_rate(rate: f64) -> String {
    if !rate.is_finite() || rate <= 0.0 {
        return "--".to_owned();
    }
    let abs = rate.abs();
    if abs >= 1000.0 {
        format!("{:.2}", rate)
    } else if abs >= 1.0 {
        format!("{:.4}", rate)
    } else if abs >= 0.01 {
        format!("{:.4}", rate)
    } else {
        format!("{:.6}", rate)
    }
}

fn pick_decimals(val: f64) -> usize {
    let abs = val.abs();
    if abs == 0.0 || abs >= 0.01 {
        2
    } else if abs >= 0.0001 {
        4
    } else {
        6
    }
}

fn trim_trailing_zeros(mut s: String) -> String {
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" {
        "0".to_owned()
    } else {
        s
    }
}

fn add_thousands_sep(raw: &str) -> String {
    let (sign, rest) = if let Some(stripped) = raw.strip_prefix('-') {
        ("-", stripped)
    } else {
        ("", raw)
    };

    let (int_part, frac_part) = match rest.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (rest, None),
    };

    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3 + 8);
    grouped.push_str(sign);

    let bytes = int_part.as_bytes();
    let len = bytes.len();
    for (idx, &b) in bytes.iter().enumerate() {
        if idx > 0 && (len - idx) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(b as char);
    }

    if let Some(frac) = frac_part {
        grouped.push('.');
        grouped.push_str(frac);
    }

    grouped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_arithmetic_and_precedence() {
        assert!((eval_expr("19.9*3").unwrap() - 59.7).abs() < 1e-9);
        assert!((eval_expr("1200+300").unwrap() - 1500.0).abs() < 1e-9);
        assert!((eval_expr("2 + 3 * 4").unwrap() - 14.0).abs() < 1e-9);
        assert!((eval_expr("(2 + 3) * 4").unwrap() - 20.0).abs() < 1e-9);
        assert!((eval_expr("1,200.50 / 2").unwrap() - 600.25).abs() < 1e-9);
        assert!((eval_expr("-5 + 12.5").unwrap() - 7.5).abs() < 1e-9);
        assert!((eval_expr("10×3÷2").unwrap() - 15.0).abs() < 1e-9);
        assert!(eval_expr("10 / 0").is_none());
        assert!(eval_expr("19.9*").is_none());
        assert!(eval_expr("").is_none());
    }

    #[test]
    fn test_formatting() {
        assert_eq!(format_display(12345.678), "12,345.68");
        assert_eq!(format_display(0.00456), "0.0046");
        assert_eq!(format_display(0.0), "0.00");
        assert_eq!(format_copyable(12345.678), "12345.68");
        assert_eq!(format_editable(100.0), "100");
        assert_eq!(format_editable(19.90), "19.9");
        assert!(is_compound_expression("19.9*3"));
        assert!(!is_compound_expression("-120.5"));
    }
}
