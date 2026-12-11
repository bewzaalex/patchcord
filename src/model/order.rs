//! The natural order of names: ports on a block's side (UI-ENGINE-BLOCK-06), devices in
//! Devices (UI-ENGINE-DEVICES-01).

/// A part of a name as ports are ordered by it: a number as a number, before words; words
/// with no difference between capital and small letters.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NamePart {
    Number(u64),
    Word(String),
}

pub fn name_parts(name: &str) -> Vec<NamePart> {
    let mut parts = Vec::new();
    let mut rest = name;
    while let Some(c) = rest.chars().next() {
        let digit = c.is_ascii_digit();
        let end = rest
            .find(|ch: char| ch.is_ascii_digit() != digit)
            .unwrap_or(rest.len());
        let (part, more) = rest.split_at(end);
        parts.push(match part.parse() {
            Ok(n) if digit => NamePart::Number(n),
            _ => NamePart::Word(part.to_lowercase()),
        });
        rest = more;
    }
    parts
}
