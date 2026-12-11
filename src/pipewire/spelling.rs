//! How `pw-dump` spells what PipeWire gives as text: a property's value, a list of flags, a
//! metadata value. Patchcord keeps objects in `pw-dump`'s form, so these are its rules, as
//! PipeWire 1.6 has them: `true` and `false` are written as such, a whole number as a number,
//! a float as a float with six decimals, anything else as a string (UI-ENGINE-INSPECT-02).

use pipewire::spa::utils::dict::DictRef;
use serde_json::{Map, Value};

/// A text value as `pw-dump` writes it (its `put_value`): missing is `null`.
pub fn simple(text: Option<&str>) -> Value {
    let Some(text) = text else {
        return Value::Null;
    };
    if let Ok(b) = text.parse::<bool>() {
        return Value::Bool(b);
    }
    // as spa_atoi64's strtoll reads it, white space before it skipped (1.6.9 pw-dump.c:319,
    // spa/utils/string.h); Rust's parser takes the sign and the digits as it does
    let int = text.trim_start_matches([' ', '\t', '\n', '\x0b', '\x0c', '\r']);
    if let Ok(n) = int.parse::<i64>() {
        return n.into();
    }
    // only what spa_json_parse_float takes: Rust's parser takes «inf» and «nan» too, which
    // pw-dump keeps as words (1.6.9 spa/utils/json-core.h)
    let float_like = text
        .chars()
        .all(|c| matches!(c, '+' | '-' | '0'..='9' | '.' | 'e' | 'E'));
    if let Some(f) = float_like.then(|| text.parse::<f32>().ok()).flatten() {
        return float(f);
    }
    Value::String(text.to_string())
}

/// A float as `pw-dump` writes it, with six decimals, read back as a number; one that isn't
/// a normal number is written as 0, or as the largest float.
pub fn float(v: f32) -> Value {
    let v = if v.is_normal() {
        v
    } else if v.is_infinite() {
        if v.is_sign_negative() {
            f32::MIN_POSITIVE
        } else {
            f32::MAX
        }
    } else {
        0.0
    };
    let written: f64 = format!("{v:.6}").parse().unwrap_or(0.0);
    serde_json::Number::from_f64(written).map_or(Value::Null, Value::Number)
}

/// Properties, each value spelled as `pw-dump` spells it, sorted by key as it sorts them.
pub fn dict(dict: Option<&DictRef>) -> Value {
    let mut items: Vec<(&str, &str)> = dict.into_iter().flat_map(|d| d.iter()).collect();
    items.sort_by(|a, b| a.0.cmp(b.0));
    let mut map = Map::new();
    for (k, v) in items {
        map.insert(k.to_string(), simple(Some(v)));
    }
    Value::Object(map)
}

/// The names of the flags set, in the order given: `["props", "params"]`.
pub fn flags(bits: u64, names: &[(&str, u64)]) -> Value {
    Value::Array(
        names
            .iter()
            .filter(|(_, bit)| bits & bit != 0)
            .map(|(name, _)| Value::String((*name).to_string()))
            .collect(),
    )
}

/// Permissions as `pw-dump` writes them: `["r", "w", "x", "m"]`.
pub fn permissions(bits: u32) -> Value {
    use pipewire::sys::{PW_PERM_L, PW_PERM_M, PW_PERM_R, PW_PERM_W, PW_PERM_X};
    flags(
        u64::from(bits),
        &[
            ("r", PW_PERM_R.into()),
            ("w", PW_PERM_W.into()),
            ("x", PW_PERM_X.into()),
            ("m", PW_PERM_M.into()),
            ("l", PW_PERM_L.into()),
        ],
    )
}

/// A metadata entry's value: read as SPA's JSON when its type says it is JSON, as `pw-dump`
/// does; otherwise as a property's value.
pub fn metadata_value(kind: Option<&str>, value: &str) -> Value {
    if kind == Some("Spa:String:JSON") {
        let mut reader = SpaJson {
            text: value.as_bytes(),
            at: 0,
        };
        if let Some(v) = reader.value() {
            return v;
        }
    }
    simple(Some(value))
}

/// SPA's JSON, which is looser than JSON: `{ name = "Mono" default = false }`; keys may go
/// unquoted, `=`, `:` and `,` all part things, `#` starts a comment. Read as `pw-dump` reads it:
/// a quoted string as a string, any other word as a property's value (`simple`).
struct SpaJson<'a> {
    text: &'a [u8],
    at: usize,
}

impl SpaJson<'_> {
    fn skip(&mut self) {
        while let Some(&c) = self.text.get(self.at) {
            match c {
                b' ' | b'\t' | b'\n' | b'\r' | b',' | b':' | b'=' => self.at += 1,
                b'#' => {
                    while self.text.get(self.at).is_some_and(|&c| c != b'\n') {
                        self.at += 1;
                    }
                }
                _ => break,
            }
        }
    }

    /// The next value; None at the end of the text or of a container.
    fn value(&mut self) -> Option<Value> {
        self.skip();
        match *self.text.get(self.at)? {
            b'{' => {
                self.at += 1;
                let mut m = Map::new();
                loop {
                    self.skip();
                    if self.text.get(self.at).is_none_or(|&c| c == b'}') {
                        self.at += 1;
                        return Some(Value::Object(m));
                    }
                    let key = match self.value()? {
                        Value::String(s) => s,
                        other => other.to_string(),
                    };
                    let v = self.value().unwrap_or(Value::Null);
                    m.insert(key, v);
                }
            }
            b'[' => {
                self.at += 1;
                let mut list = Vec::new();
                loop {
                    self.skip();
                    if self.text.get(self.at).is_none_or(|&c| c == b']') {
                        self.at += 1;
                        return Some(Value::Array(list));
                    }
                    list.push(self.value()?);
                }
            }
            b'}' | b']' => None,
            b'"' => {
                let start = self.at;
                self.at += 1;
                while let Some(&c) = self.text.get(self.at) {
                    self.at += 1;
                    match c {
                        b'\\' => self.at += 1,
                        b'"' => break,
                        _ => {}
                    }
                }
                let quoted =
                    String::from_utf8_lossy(&self.text[start..self.at.min(self.text.len())]);
                Some(Value::String(
                    serde_json::from_str(&quoted)
                        .unwrap_or_else(|_| quoted.trim_matches('"').to_string()),
                ))
            }
            _ => {
                let start = self.at;
                while self.text.get(self.at).is_some_and(|&c| {
                    !matches!(
                        c,
                        b' ' | b'\t'
                            | b'\n'
                            | b'\r'
                            | b','
                            | b':'
                            | b'='
                            | b'{'
                            | b'}'
                            | b'['
                            | b']'
                            | b'"'
                            | b'#'
                    )
                }) {
                    self.at += 1;
                }
                let word = String::from_utf8_lossy(&self.text[start..self.at]);
                Some(simple(Some(&word)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn values_spelled_as_pw_dump_spells_them() {
        assert_eq!(simple(Some("48000")), json!(48000));
        assert_eq!(simple(Some("-0.5")), json!(-0.5));
        assert_eq!(simple(Some("0.1")), json!(0.1));
        assert_eq!(simple(Some("true")), json!(true));
        assert_eq!(simple(Some("")), json!(""));
        assert_eq!(simple(Some("null")), json!("null"));
        assert_eq!(simple(None), Value::Null);
        assert_eq!(simple(Some("{ a = 1 }")), json!("{ a = 1 }"));
        assert_eq!(simple(Some("alsa_output.usb")), json!("alsa_output.usb"));
        // words Rust reads as floats and pw-dump doesn't
        for word in ["inf", "-Infinity", "NaN", "nan"] {
            assert_eq!(simple(Some(word)), json!(word), "{word}");
        }
        assert_eq!(simple(Some("1e3")), json!(1000.0));
        // white space before a whole number skipped, as strtoll does; after it, not a number
        assert_eq!(simple(Some(" 5")), json!(5));
        assert_eq!(simple(Some("\t-5")), json!(-5));
        assert_eq!(simple(Some("5 ")), json!("5 "));
        assert_eq!(simple(Some(" ")), json!(" "));
    }

    #[test]
    fn spa_json_read_as_pw_dump_reads_it() {
        let json = Some("Spa:String:JSON");
        assert_eq!(
            metadata_value(json, "{ name = \"Mono\" default = false min = 0.064 }"),
            json!({ "name": "Mono", "default": false, "min": 0.064 })
        );
        assert_eq!(
            metadata_value(json, "{\"name\": \"alsa_output.usb\"}"),
            json!({ "name": "alsa_output.usb" })
        );
        assert_eq!(metadata_value(json, "null"), json!("null"));
        assert_eq!(metadata_value(json, "[ 1, 2 ]"), json!([1, 2]));
        assert_eq!(metadata_value(None, "2"), json!(2));
    }
}
