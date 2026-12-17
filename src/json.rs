
// Minimal JSON parser/escaper (std only): objects, arrays, strings, numbers, bool, null.
#[derive(Debug, Clone, PartialEq)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(Vec<(String, Json)>) }
impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        if let Json::Obj(m) = self { m.iter().find(|(k, _)| k == key).map(|(_, v)| v) } else { None }
    }
    pub fn as_str(&self) -> &str { if let Json::Str(s) = self { s } else { "" } }
    pub fn as_num(&self) -> f64 { if let Json::Num(n) = self { *n } else { 0.0 } }
    pub fn as_arr(&self) -> &[Json] { if let Json::Arr(a) = self { a } else { &[] } }
}
pub fn esc(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c) }
    }
    out
}
struct P<'a> { b: &'a [u8], i: usize }
impl<'a> P<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && (self.b[self.i] as char).is_whitespace() { self.i += 1; } }
    fn peek(&mut self) -> u8 { self.ws(); if self.i < self.b.len() { self.b[self.i] } else { 0 } }
    fn val(&mut self) -> Result<Json, String> {
        match self.peek() {
            b'{' => { self.i += 1; let mut m = Vec::new();
                if self.peek() == b'}' { self.i += 1; return Ok(Json::Obj(m)); }
                loop { let k = match self.val()? { Json::Str(s) => s, _ => return Err("object key".into()) };
                    if self.peek() != b':' { return Err("expected :".into()); } self.i += 1;
                    let v = self.val()?; m.push((k, v));
                    match self.peek() { b',' => { self.i += 1; } b'}' => { self.i += 1; break; }
                        _ => return Err("expected , or }".into()) } }
                Ok(Json::Obj(m)) }
            b'[' => { self.i += 1; let mut a = Vec::new();
                if self.peek() == b']' { self.i += 1; return Ok(Json::Arr(a)); }
                loop { a.push(self.val()?);
                    match self.peek() { b',' => { self.i += 1; } b']' => { self.i += 1; break; }
                        _ => return Err("expected , or ]".into()) } }
                Ok(Json::Arr(a)) }
            b'"' => Ok(Json::Str(self.string()?)),
            b't' => { self.lit("true")?; Ok(Json::Bool(true)) }
            b'f' => { self.lit("false")?; Ok(Json::Bool(false)) }
            b'n' => { self.lit("null")?; Ok(Json::Null) }
            _ => self.num(),
        }
    }
    fn lit(&mut self, s: &str) -> Result<(), String> {
        if self.b[self.i..].starts_with(s.as_bytes()) { self.i += s.len(); Ok(()) } else { Err("bad literal".into()) }
    }
    fn num(&mut self) -> Result<Json, String> {
        let start = self.i;
        while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
        std::str::from_utf8(&self.b[start..self.i]).unwrap_or("").parse::<f64>()
            .map(Json::Num).map_err(|_| "bad number".to_string())
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; let mut out = String::new();
        while self.i < self.b.len() {
            match self.b[self.i] {
                b'"' => { self.i += 1; return Ok(out); }
                b'\\' => { self.i += 1; if self.i >= self.b.len() { break; }
                    match self.b[self.i] {
                        b'n' => out.push('\n'), b't' => out.push('\t'), b'r' => out.push('\r'),
                        b'u' => { let h = std::str::from_utf8(&self.b[self.i + 1..(self.i + 5).min(self.b.len())]).unwrap_or("0");
                            let cp = u32::from_str_radix(h, 16).unwrap_or(0xfffd);
                            out.push(char::from_u32(cp).unwrap_or('\u{fffd}')); self.i += 4; }
                        c => out.push(c as char),
                    } self.i += 1; }
                _ => { let s = std::str::from_utf8(&self.b[self.i..]).map_err(|_| "utf8")?;
                    let c = s.chars().next().unwrap(); out.push(c); self.i += c.len_utf8(); }
            }
        }
        Err("unterminated string".into())
    }
}
pub fn parse(text: &str) -> Result<Json, String> {
    let mut p = P { b: text.as_bytes(), i: 0 };
    let v = p.val()?; p.ws();
    if p.i != p.b.len() { return Err("trailing characters".into()); }
    Ok(v)
}
