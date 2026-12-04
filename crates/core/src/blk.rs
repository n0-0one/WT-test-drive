//! Dagor BLK text format: typed tree, text writer, text parser and the
//! datamine `.blkx` (JSON) importer.
//!
//! Text syntax (as written by the War Thunder mission editor):
//! `name:t="text"`, `flag:b=yes`, `n:i=1`, `big:i64=1`, `x:r=1.5`,
//! `v:p2=1, 2`, `v:p3=1, 2, 3`, `v:p4=1, 2, 3, 4`, `v:ip2=1, 2`, `v:ip3=1, 2, 3`,
//! `col:c=255, 255, 255, 255`, `tm:m=[[1, 0, 0] [0, 1, 0] [0, 0, 1] [x, y, z]]`,
//! blocks `name{ ... }`. Parameters and blocks may repeat; order is kept.

use std::fmt::Write as _;

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Str(String),
    Bool(bool),
    Int(i32),
    Int64(i64),
    Real(f32),
    P2([f32; 2]),
    P3([f32; 3]),
    P4([f32; 4]),
    Ip2([i32; 2]),
    Ip3([i32; 3]),
    Color([u8; 4]),
    Tm([[f32; 3]; 4]),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    P(Val),
    B(Block),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub items: Vec<(String, Item)>,
}

impl Val {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Val::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match *self {
            Val::Int(v) => Some(v as i64),
            Val::Int64(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_f32(&self) -> Option<f32> {
        match *self {
            Val::Real(v) => Some(v),
            Val::Int(v) => Some(v as f32),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match *self {
            Val::Bool(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_tm(&self) -> Option<[[f32; 3]; 4]> {
        match *self {
            Val::Tm(v) => Some(v),
            _ => None,
        }
    }
    fn type_tag(&self) -> &'static str {
        match self {
            Val::Str(_) => "t",
            Val::Bool(_) => "b",
            Val::Int(_) => "i",
            Val::Int64(_) => "i64",
            Val::Real(_) => "r",
            Val::P2(_) => "p2",
            Val::P3(_) => "p3",
            Val::P4(_) => "p4",
            Val::Ip2(_) => "ip2",
            Val::Ip3(_) => "ip3",
            Val::Color(_) => "c",
            Val::Tm(_) => "m",
        }
    }
}

impl Block {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn param(&self, name: &str) -> Option<&Val> {
        self.items.iter().find_map(|(k, it)| match it {
            Item::P(v) if k == name => Some(v),
            _ => None,
        })
    }
    pub fn params<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Val> + 'a {
        self.items.iter().filter_map(move |(k, it)| match it {
            Item::P(v) if k == name => Some(v),
            _ => None,
        })
    }
    pub fn str(&self, name: &str) -> Option<&str> {
        self.param(name).and_then(Val::as_str)
    }
    pub fn block(&self, name: &str) -> Option<&Block> {
        self.items.iter().find_map(|(k, it)| match it {
            Item::B(b) if k == name => Some(b),
            _ => None,
        })
    }
    pub fn block_mut(&mut self, name: &str) -> Option<&mut Block> {
        self.items.iter_mut().find_map(|(k, it)| match it {
            Item::B(b) if k == name => Some(b),
            _ => None,
        })
    }
    pub fn blocks<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Block> + 'a {
        self.items.iter().filter_map(move |(k, it)| match it {
            Item::B(b) if k == name => Some(b),
            _ => None,
        })
    }
    pub fn blocks_mut<'a>(&'a mut self, name: &'a str) -> impl Iterator<Item = &'a mut Block> + 'a {
        self.items.iter_mut().filter_map(move |(k, it)| match it {
            Item::B(b) if k == name => Some(b),
            _ => None,
        })
    }
    /// All child blocks with their names.
    pub fn child_blocks(&self) -> impl Iterator<Item = (&str, &Block)> {
        self.items.iter().filter_map(|(k, it)| match it {
            Item::B(b) => Some((k.as_str(), b)),
            _ => None,
        })
    }
    pub fn child_blocks_mut(&mut self) -> impl Iterator<Item = (&str, &mut Block)> {
        self.items.iter_mut().filter_map(|(k, it)| match it {
            Item::B(b) => Some((k.as_str(), b)),
            _ => None,
        })
    }
    /// Get or create a child block (first match).
    pub fn ensure_block(&mut self, name: &str) -> &mut Block {
        let idx = self
            .items
            .iter()
            .position(|(k, it)| k == name && matches!(it, Item::B(_)));
        let idx = match idx {
            Some(i) => i,
            None => {
                self.items.push((name.to_string(), Item::B(Block::new())));
                self.items.len() - 1
            }
        };
        match &mut self.items[idx].1 {
            Item::B(b) => b,
            Item::P(_) => unreachable!(),
        }
    }
    /// Replace the first parameter with this name, or append it.
    pub fn set(&mut self, name: &str, v: Val) -> &mut Self {
        if let Some((_, it)) = self
            .items
            .iter_mut()
            .find(|(k, it)| k == name && matches!(it, Item::P(_)))
        {
            *it = Item::P(v);
        } else {
            self.items.push((name.to_string(), Item::P(v)));
        }
        self
    }
    pub fn push(&mut self, name: &str, v: Val) -> &mut Self {
        self.items.push((name.to_string(), Item::P(v)));
        self
    }
    pub fn push_block(&mut self, name: &str, b: Block) -> &mut Self {
        self.items.push((name.to_string(), Item::B(b)));
        self
    }
    pub fn remove_all(&mut self, name: &str) {
        self.items.retain(|(k, _)| k != name);
    }
    pub fn retain_blocks(&mut self, name: &str, mut keep: impl FnMut(&Block) -> bool) {
        self.items.retain(|(k, it)| match it {
            Item::B(b) if k == name => keep(b),
            _ => true,
        });
    }

    // ---- builders -------------------------------------------------------
    pub fn t(mut self, name: &str, v: &str) -> Self {
        self.push(name, Val::Str(v.to_string()));
        self
    }
    pub fn b(mut self, name: &str, v: bool) -> Self {
        self.push(name, Val::Bool(v));
        self
    }
    pub fn i(mut self, name: &str, v: i32) -> Self {
        self.push(name, Val::Int(v));
        self
    }
    pub fn r(mut self, name: &str, v: f32) -> Self {
        self.push(name, Val::Real(v));
        self
    }
    pub fn p2(mut self, name: &str, v: [f32; 2]) -> Self {
        self.push(name, Val::P2(v));
        self
    }
    pub fn p3(mut self, name: &str, v: [f32; 3]) -> Self {
        self.push(name, Val::P3(v));
        self
    }
    pub fn m(mut self, name: &str, v: [[f32; 3]; 4]) -> Self {
        self.push(name, Val::Tm(v));
        self
    }
    pub fn blk(mut self, name: &str, b: Block) -> Self {
        self.push_block(name, b);
        self
    }

    // ---- text output ----------------------------------------------------
    pub fn to_text(&self) -> String {
        let mut out = String::with_capacity(4096);
        write_block(&mut out, self, 0);
        out
    }
}

fn fmt_real(out: &mut String, v: f32) {
    if !v.is_finite() {
        out.push('0');
        return;
    }
    let v = if v == 0.0 { 0.0 } else { v }; // no "-0"
    let _ = write!(out, "{v}");
}

fn escape_str(s: &str) -> String {
    // Dagor BLK quoted strings use '~' as the escape character.
    let mut o = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '~' => o.push_str("~~"),
            '"' => o.push_str("~\""),
            '\n' => o.push_str("~n"),
            '\r' => o.push_str("~r"),
            '\t' => o.push_str("~t"),
            _ => o.push(c),
        }
    }
    o
}

fn write_val(out: &mut String, v: &Val) {
    match v {
        Val::Str(s) => {
            out.push('"');
            out.push_str(&escape_str(s));
            out.push('"');
        }
        Val::Bool(b) => out.push_str(if *b { "yes" } else { "no" }),
        Val::Int(i) => {
            let _ = write!(out, "{i}");
        }
        Val::Int64(i) => {
            let _ = write!(out, "{i}");
        }
        Val::Real(r) => fmt_real(out, *r),
        Val::P2(a) => write_list(out, a),
        Val::P3(a) => write_list(out, a),
        Val::P4(a) => write_list(out, a),
        Val::Ip2(a) => {
            let _ = write!(out, "{}, {}", a[0], a[1]);
        }
        Val::Ip3(a) => {
            let _ = write!(out, "{}, {}, {}", a[0], a[1], a[2]);
        }
        Val::Color(c) => {
            let _ = write!(out, "{}, {}, {}, {}", c[0], c[1], c[2], c[3]);
        }
        Val::Tm(m) => {
            out.push('[');
            for (i, row) in m.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                out.push('[');
                write_list(out, row);
                out.push(']');
            }
            out.push(']');
        }
    }
}

fn write_list(out: &mut String, a: &[f32]) {
    for (i, v) in a.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        fmt_real(out, *v);
    }
}

fn write_block(out: &mut String, b: &Block, depth: usize) {
    for (name, it) in &b.items {
        for _ in 0..depth {
            out.push_str("  ");
        }
        match it {
            Item::P(v) => {
                out.push_str(name);
                out.push(':');
                out.push_str(v.type_tag());
                out.push('=');
                write_val(out, v);
                out.push('\n');
            }
            Item::B(child) => {
                out.push_str(name);
                if child.items.is_empty() {
                    out.push_str("{}\n");
                } else {
                    out.push_str("{\n");
                    write_block(out, child, depth + 1);
                    for _ in 0..depth {
                        out.push_str("  ");
                    }
                    out.push_str("}\n");
                }
            }
        }
    }
}

// ---- text parser -------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub line: usize,
    pub msg: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "BLK line {}: {}", self.line, self.msg)
    }
}
impl std::error::Error for ParseError {}

struct P<'a> {
    s: &'a [u8],
    i: usize,
    line: usize,
}

impl<'a> P<'a> {
    fn err<T>(&self, msg: impl Into<String>) -> Result<T, ParseError> {
        Err(ParseError { line: self.line, msg: msg.into() })
    }
    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }
    fn skip_ws(&mut self) {
        while let Some(c) = self.peek() {
            match c {
                b'\n' => {
                    self.line += 1;
                    self.i += 1;
                }
                b' ' | b'\t' | b'\r' | b';' => self.i += 1,
                b'/' if self.s.get(self.i + 1) == Some(&b'/') => {
                    while let Some(c) = self.peek() {
                        if c == b'\n' {
                            break;
                        }
                        self.i += 1;
                    }
                }
                b'/' if self.s.get(self.i + 1) == Some(&b'*') => {
                    self.i += 2;
                    while self.i < self.s.len() && !(self.s[self.i] == b'*' && self.s.get(self.i + 1) == Some(&b'/')) {
                        if self.s[self.i] == b'\n' {
                            self.line += 1;
                        }
                        self.i += 1;
                    }
                    self.i = (self.i + 2).min(self.s.len());
                }
                0xEF if self.s[self.i..].starts_with(&[0xEF, 0xBB, 0xBF]) => self.i += 3,
                _ => break,
            }
        }
    }
    fn skip_inline_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r')) {
            self.i += 1;
        }
    }
    fn name(&mut self) -> Result<String, ParseError> {
        if self.peek() == Some(b'"') {
            return self.quoted();
        }
        let st = self.i;
        while let Some(c) = self.peek() {
            if c.is_ascii_whitespace() || matches!(c, b'{' | b'}' | b':' | b'=' | b';' | b'"') {
                break;
            }
            self.i += 1;
        }
        if st == self.i {
            return self.err("expected a name");
        }
        Ok(String::from_utf8_lossy(&self.s[st..self.i]).into_owned())
    }
    fn quoted(&mut self) -> Result<String, ParseError> {
        let q = self.peek().unwrap_or(b'"');
        self.i += 1;
        let mut out = Vec::new();
        loop {
            let Some(c) = self.peek() else { return self.err("unterminated string") };
            self.i += 1;
            if c == q {
                break;
            }
            if c == b'~' {
                let Some(e) = self.peek() else { return self.err("bad escape") };
                self.i += 1;
                out.push(match e {
                    b'n' => b'\n',
                    b'r' => b'\r',
                    b't' => b'\t',
                    other => other,
                });
                continue;
            }
            if c == b'\n' {
                self.line += 1;
            }
            out.push(c);
        }
        Ok(String::from_utf8_lossy(&out).into_owned())
    }
    fn raw_value(&mut self) -> &'a str {
        let st = self.i;
        // values end at newline, ';' or '}' (matrices may contain spaces and brackets)
        let mut depth = 0i32;
        while let Some(c) = self.peek() {
            match c {
                b'[' => depth += 1,
                b']' => depth -= 1,
                b'\n' | b';' | b'}' if depth <= 0 => break,
                _ => {}
            }
            self.i += 1;
        }
        std::str::from_utf8(&self.s[st..self.i]).unwrap_or("").trim()
    }
    fn block_body(&mut self, top: bool) -> Result<Block, ParseError> {
        let mut b = Block::new();
        loop {
            self.skip_ws();
            match self.peek() {
                None if top => return Ok(b),
                None => return self.err("unexpected end of input, missing '}'"),
                Some(b'}') if !top => {
                    self.i += 1;
                    return Ok(b);
                }
                Some(b'}') => return self.err("unexpected '}'"),
                _ => {}
            }
            let name = self.name()?;
            self.skip_inline_ws();
            match self.peek() {
                Some(b'{') => {
                    self.i += 1;
                    let child = self.block_body(false)?;
                    b.items.push((name, Item::B(child)));
                }
                Some(b':') => {
                    self.i += 1;
                    let st = self.i;
                    while let Some(c) = self.peek() {
                        if c == b'=' || c.is_ascii_whitespace() {
                            break;
                        }
                        self.i += 1;
                    }
                    let ty = String::from_utf8_lossy(&self.s[st..self.i]).to_ascii_lowercase();
                    self.skip_inline_ws();
                    if self.peek() != Some(b'=') {
                        return self.err(format!("expected '=' after {name}:{ty}"));
                    }
                    self.i += 1;
                    self.skip_inline_ws();
                    let v = self.value(&ty)?;
                    b.items.push((name, Item::P(v)));
                }
                _ => {
                    self.skip_ws();
                    if self.peek() == Some(b'{') {
                        self.i += 1;
                        let child = self.block_body(false)?;
                        b.items.push((name, Item::B(child)));
                    } else {
                        return self.err(format!("expected '{{' or ':' after '{name}'"));
                    }
                }
            }
        }
    }
    fn value(&mut self, ty: &str) -> Result<Val, ParseError> {
        if ty == "t" {
            if matches!(self.peek(), Some(b'"' | b'\'')) {
                return Ok(Val::Str(self.quoted()?));
            }
            return Ok(Val::Str(self.raw_value().to_string()));
        }
        let raw = self.raw_value();
        let line = self.line;
        let bad = |what: &str| ParseError { line, msg: format!("bad {what} value '{raw}'") };
        let floats = |n: usize| -> Result<Vec<f32>, ParseError> {
            let v: Result<Vec<f32>, _> = raw.split(',').map(|x| x.trim().parse::<f32>()).collect();
            match v {
                Ok(v) if v.len() == n => Ok(v),
                _ => Err(bad(ty)),
            }
        };
        let ints = |n: usize| -> Result<Vec<i64>, ParseError> {
            let v: Result<Vec<i64>, _> = raw.split(',').map(|x| x.trim().parse::<i64>()).collect();
            match v {
                Ok(v) if v.len() == n => Ok(v),
                _ => Err(bad(ty)),
            }
        };
        Ok(match ty {
            "b" => match raw.to_ascii_lowercase().as_str() {
                "yes" | "true" | "on" | "1" => Val::Bool(true),
                "no" | "false" | "off" | "0" => Val::Bool(false),
                _ => return Err(bad("b")),
            },
            "i" => Val::Int(raw.parse().map_err(|_| bad("i"))?),
            "i64" => Val::Int64(raw.parse().map_err(|_| bad("i64"))?),
            "r" => Val::Real(raw.parse().map_err(|_| bad("r"))?),
            "p2" => {
                let v = floats(2)?;
                Val::P2([v[0], v[1]])
            }
            "p3" => {
                let v = floats(3)?;
                Val::P3([v[0], v[1], v[2]])
            }
            "p4" => {
                let v = floats(4)?;
                Val::P4([v[0], v[1], v[2], v[3]])
            }
            "ip2" => {
                let v = ints(2)?;
                Val::Ip2([v[0] as i32, v[1] as i32])
            }
            "ip3" => {
                let v = ints(3)?;
                Val::Ip3([v[0] as i32, v[1] as i32, v[2] as i32])
            }
            "c" => {
                let v = ints(4)?;
                let c = |x: i64| x.clamp(0, 255) as u8;
                Val::Color([c(v[0]), c(v[1]), c(v[2]), c(v[3])])
            }
            "m" => {
                let cleaned: String = raw.chars().map(|c| if c == '[' || c == ']' || c == ',' { ' ' } else { c }).collect();
                let v: Result<Vec<f32>, _> = cleaned.split_whitespace().map(str::parse::<f32>).collect();
                match v {
                    Ok(v) if v.len() == 12 => Val::Tm([
                        [v[0], v[1], v[2]],
                        [v[3], v[4], v[5]],
                        [v[6], v[7], v[8]],
                        [v[9], v[10], v[11]],
                    ]),
                    _ => return Err(bad("m")),
                }
            }
            other => return Err(ParseError { line, msg: format!("unknown type '{other}'") }),
        })
    }
}

pub fn parse(text: &str) -> Result<Block, ParseError> {
    let mut p = P { s: text.as_bytes(), i: 0, line: 1 };
    p.block_body(true)
}

// ---- datamine .blkx (JSON) importer -------------------------------------

/// Convert a datamine `.blkx` JSON document to a typed BLK tree.
///
/// The datamine JSON drops BLK types; they are restored from the value shape:
/// strings→t, bools→b, integers→i (i64 when out of range), floats→r,
/// key `tm` or a list of four 3-float lists→m, 2/3/4 floats→p2/p3/p4,
/// 2/3 integers→ip2/ip3, 4 integers on a colour key→c, any other list→repeated entries.
/// These rules were checked against every list shape in `mis.vromfs.bin_u/gamedata/missions`.
pub fn from_blkx(v: &serde_json::Value) -> Block {
    let mut b = Block::new();
    if let serde_json::Value::Object(map) = v {
        for (k, val) in map {
            push_json(&mut b, k, val);
        }
    }
    b
}

fn json_num(n: &serde_json::Number) -> Val {
    if let Some(i) = n.as_i64() {
        if n.is_i64() || n.is_u64() {
            return if i >= i32::MIN as i64 && i <= i32::MAX as i64 { Val::Int(i as i32) } else { Val::Int64(i) };
        }
    }
    Val::Real(n.as_f64().unwrap_or(0.0) as f32)
}

fn is_int(v: &serde_json::Value) -> bool {
    matches!(v, serde_json::Value::Number(n) if n.is_i64() || n.is_u64())
}

fn as_floats(a: &[serde_json::Value]) -> Option<Vec<f32>> {
    a.iter().map(|x| x.as_f64().map(|f| f as f32)).collect()
}

fn push_json(b: &mut Block, k: &str, val: &serde_json::Value) {
    use serde_json::Value as J;
    match val {
        J::Null => {}
        J::Bool(x) => {
            b.push(k, Val::Bool(*x));
        }
        J::Number(n) => {
            b.push(k, json_num(n));
        }
        J::String(s) => {
            b.push(k, Val::Str(s.clone()));
        }
        J::Object(_) => {
            b.push_block(k, from_blkx(val));
        }
        J::Array(a) => {
            if a.is_empty() {
                return;
            }
            let all_num = a.iter().all(|x| x.is_number());
            let all_list = a.iter().all(|x| x.is_array());
            if all_list && (k == "tm" || (a.len() == 4 && a.iter().all(|r| r.as_array().is_some_and(|r| r.len() == 3 && r.iter().all(|x| x.is_number()))) && k.ends_with("tm"))) {
                if let Some(rows) = a.iter().map(|r| r.as_array().and_then(|r| as_floats(r))).collect::<Option<Vec<_>>>() {
                    if rows.len() == 4 && rows.iter().all(|r| r.len() == 3) {
                        b.push(
                            k,
                            Val::Tm([
                                [rows[0][0], rows[0][1], rows[0][2]],
                                [rows[1][0], rows[1][1], rows[1][2]],
                                [rows[2][0], rows[2][1], rows[2][2]],
                                [rows[3][0], rows[3][1], rows[3][2]],
                            ]),
                        );
                        return;
                    }
                }
            }
            if all_num && (2..=4).contains(&a.len()) {
                let ints = a.iter().all(is_int);
                let colour_key = k.to_ascii_lowercase().contains("colo");
                if ints {
                    let iv: Vec<i64> = a.iter().filter_map(|x| x.as_i64()).collect();
                    match (iv.len(), colour_key) {
                        (4, true) if iv.iter().all(|x| (0..=255).contains(x)) => {
                            b.push(k, Val::Color([iv[0] as u8, iv[1] as u8, iv[2] as u8, iv[3] as u8]));
                            return;
                        }
                        (2, _) if k != "partNo" => {
                            b.push(k, Val::Ip2([iv[0] as i32, iv[1] as i32]));
                            return;
                        }
                        (3, _) if k != "partNo" => {
                            b.push(k, Val::Ip3([iv[0] as i32, iv[1] as i32, iv[2] as i32]));
                            return;
                        }
                        _ => {}
                    }
                } else if let Some(f) = as_floats(a) {
                    match f.len() {
                        2 => b.push(k, Val::P2([f[0], f[1]])),
                        3 => b.push(k, Val::P3([f[0], f[1], f[2]])),
                        _ => b.push(k, Val::P4([f[0], f[1], f[2], f[3]])),
                    };
                    return;
                }
            }
            // repeated entries
            for x in a {
                push_json(b, k, x);
            }
        }
    }
}

// ---- small math helpers for unit transforms ------------------------------

/// Unit transform rows are [right, up, forward, position] (row 1 is the world up axis, Y-up).
pub fn tm_pos(tm: &[[f32; 3]; 4]) -> [f32; 3] {
    tm[3]
}

/// Yaw-only transform at `pos`, heading `yaw_deg` measured from +X towards +Z.
pub fn tm_yaw(pos: [f32; 3], yaw_deg: f32) -> [[f32; 3]; 4] {
    let (s, c) = yaw_deg.to_radians().sin_cos();
    [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c], pos]
}

/// Rotate a transform around its own up axis by `deg`, keeping its position.
pub fn tm_rotate_yaw(tm: &[[f32; 3]; 4], deg: f32) -> [[f32; 3]; 4] {
    let (s, c) = deg.to_radians().sin_cos();
    let rot = |v: [f32; 3]| [v[0] * c - v[2] * s, v[1], v[0] * s + v[2] * c];
    [rot(tm[0]), rot(tm[1]), rot(tm[2]), tm[3]]
}

/// Heading (deg) of the transform's first row projected on the ground plane.
pub fn tm_heading(tm: &[[f32; 3]; 4]) -> f32 {
    tm[0][2].atan2(tm[0][0]).to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_text() {
        let b = Block::new()
            .t("name", "a \"q\" ~ b")
            .b("flag", true)
            .i("n", -3)
            .r("x", 1.5)
            .p2("p", [2.5, 2.0])
            .p3("v", [0.0, -0.0, 3.25])
            .m("tm", [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1724.72, 217.534, -1788.19]])
            .blk("units", Block::new().blk("tankModels", Block::new().t("unit_class", "ussr_t_80bvm")))
            .blk("empty", Block::new());
        let text = b.to_text();
        assert!(text.contains("tm:m=[[1, 0, 0] [0, 1, 0] [0, 0, 1] [1724.72, 217.534, -1788.19]]"));
        assert!(text.contains("v:p3=0, 0, 3.25"));
        assert!(text.contains("empty{}"));
        let back = parse(&text).expect("parse");
        assert_eq!(back, b);
    }

    #[test]
    fn parses_editor_style() {
        let src = "// comment\nmission_settings{ player{ army:i=1; wing:t=\"t1_player01\" }\n mission{ level:t=\"levels/firing_range.bin\" } }\nflag:b=no\n";
        let b = parse(src).unwrap();
        let ms = b.block("mission_settings").unwrap();
        assert_eq!(ms.block("player").unwrap().str("wing"), Some("t1_player01"));
        assert_eq!(b.param("flag"), Some(&Val::Bool(false)));
    }

    #[test]
    fn blkx_inference() {
        let j: serde_json::Value = serde_json::from_str(
            r#"{"army":1,"radius":-1.0,"wing":"x","ok":true,
                "tm":[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0],[1.5,2.0,3.0]],
                "formation_step":[2.5,2.0],"offset":[0.0,0.0,0.0],"rankRange":[1,5],
                "colorTeamA":[255,0,0,255],"partNo":[1,2,3,4],
                "target":["a","b"],"varSetString":[{"var":"x"},{"var":"y"}],"empty":{}}"#,
        )
        .unwrap();
        let b = from_blkx(&j);
        assert_eq!(b.param("army"), Some(&Val::Int(1)));
        assert_eq!(b.param("radius"), Some(&Val::Real(-1.0)));
        assert!(matches!(b.param("tm"), Some(Val::Tm(_))));
        assert_eq!(b.param("formation_step"), Some(&Val::P2([2.5, 2.0])));
        assert_eq!(b.param("offset"), Some(&Val::P3([0.0, 0.0, 0.0])));
        assert_eq!(b.param("rankRange"), Some(&Val::Ip2([1, 5])));
        assert_eq!(b.param("colorTeamA"), Some(&Val::Color([255, 0, 0, 255])));
        assert_eq!(b.params("partNo").count(), 4);
        assert_eq!(b.params("target").count(), 2);
        assert_eq!(b.blocks("varSetString").count(), 2);
        assert!(b.block("empty").is_some());
    }

    #[test]
    fn yaw_helpers() {
        let tm = tm_yaw([1.0, 2.0, 3.0], 90.0);
        assert!((tm_heading(&tm) - 90.0).abs() < 1e-3);
        let r = tm_rotate_yaw(&tm, -90.0);
        assert!(tm_heading(&r).abs() < 1e-3);
        assert_eq!(r[3], [1.0, 2.0, 3.0]);
    }
}
