//! A parameter, a link's format, as `pw-dump` writes it: a POD read into JSON, its keys and ids
//! named from SPA's own type tables (UI-ENGINE-INSPECT-02, 03). The rules are `pw-dump`'s, so
//! what Patchcord shows reads the same as what `pw-dump` prints: a value it leaves out (bytes,
//! a bitmap, a sequence, a pointer) is left out here too.

use super::spelling::{float, simple};
use pipewire::spa::sys as spa;
use serde_json::{Map, Value};
use std::ffi::CStr;

/// One of SPA's type tables: a list of types, each with a name and, maybe, a table of its own.
#[derive(Clone, Copy)]
struct Types(*const spa::spa_type_info);

impl Types {
    /// The table of every type, where a lookup starts when nothing narrower is known.
    fn root() -> Types {
        // SAFETY: a static table SPA defines and never changes.
        Types(unsafe { spa::spa_types })
    }

    fn entries(self) -> impl Iterator<Item = &'static spa::spa_type_info> {
        let mut at = self.0;
        std::iter::from_fn(move || {
            // SAFETY: the table ends with an entry without a name; we stop there.
            let entry = unsafe { at.as_ref()? };
            if entry.name.is_null() {
                return None;
            }
            at = unsafe { at.add(1) };
            Some(entry)
        })
    }

    /// The entry for a type, looking into the tables of entries that stand for a group
    /// (`spa_debug_type_find`).
    fn find(self, id: u32) -> Option<&'static spa::spa_type_info> {
        self.entries().find_map(|e| {
            if e.type_ == spa::SPA_ID_INVALID {
                Types::of(e)?.find(id)
            } else if e.type_ == id {
                Some(e)
            } else {
                None
            }
        })
    }

    /// The table an entry has for what is under it, if it has one.
    fn of(entry: &spa::spa_type_info) -> Option<Types> {
        (!entry.values.is_null()).then_some(Types(entry.values))
    }
}

/// A table, or the root where there is none (as SPA's lookups take a missing table).
fn or_root(types: Option<Types>) -> Types {
    types.unwrap_or_else(Types::root)
}

/// The last part of a type's name: `Spa:Enum:AudioFormat:S32P` is `S32P`.
fn short_name(entry: &spa::spa_type_info) -> String {
    // SAFETY: every entry with a name has a 0-terminated one.
    let name = unsafe { CStr::from_ptr(entry.name) }.to_string_lossy();
    name.rsplit(':').next().unwrap_or(&name).to_string()
}

/// The JSON for a whole POD: header and body, as SPA keeps it in memory.
pub fn to_json(pod: &[u8]) -> Value {
    match header(pod) {
        Some((size, kind, body)) if body.len() >= size => {
            value(Some(Types::root()), kind, &body[..size], 0).unwrap_or(Value::Null)
        }
        _ => Value::Null,
    }
}

pub(super) fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_ne_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

pub(super) fn i32_at(bytes: &[u8], at: usize) -> Option<i32> {
    Some(i32::from_ne_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// A POD's size, its type, and what follows its header.
pub(super) fn header(bytes: &[u8]) -> Option<(usize, u32, &[u8])> {
    Some((
        u32_at(bytes, 0)? as usize,
        u32_at(bytes, 4)?,
        bytes.get(8..)?,
    ))
}

/// PODs one after another, each padded to 8 bytes: a struct's fields.
pub(super) fn each_pod(mut bytes: &[u8]) -> impl Iterator<Item = (u32, &[u8])> {
    std::iter::from_fn(move || {
        let (size, kind, body) = header(bytes)?;
        let this = body.get(..size)?;
        bytes = body.get(size.next_multiple_of(8)..).unwrap_or(&[]);
        Some((kind, this))
    })
}

/// One value, its body `size` bytes long, `depth` containers in; None where `pw-dump` writes
/// nothing. A container `read-depth` in is read as null, what is in it not read: any client
/// nests them as it likes, and none may overflow this thread's stack
/// (INTEGRATION-PIPEWIRE-READ-01).
fn value(types: Option<Types>, kind: u32, body: &[u8], depth: usize) -> Option<Value> {
    let container = matches!(
        kind,
        spa::SPA_TYPE_Array | spa::SPA_TYPE_Choice | spa::SPA_TYPE_Object | spa::SPA_TYPE_Struct
    );
    if container && depth >= crate::tokens::READ_DEPTH {
        return Some(Value::Null);
    }
    match kind {
        spa::SPA_TYPE_None => Some(Value::Null),
        spa::SPA_TYPE_Bool => Some(Value::Bool(i32_at(body, 0)? != 0)),
        spa::SPA_TYPE_Id => {
            let id = u32_at(body, 0)?;
            let name = or_root(types)
                .find(id)
                .map(short_name)
                .unwrap_or_else(|| format!("id-{id:08x}"));
            Some(simple(Some(&name)))
        }
        spa::SPA_TYPE_Int => Some(i32_at(body, 0)?.into()),
        spa::SPA_TYPE_Long | spa::SPA_TYPE_Fd => {
            Some(i64::from_ne_bytes(body.get(..8)?.try_into().ok()?).into())
        }
        spa::SPA_TYPE_Float => Some(float(f32::from_ne_bytes(body.get(..4)?.try_into().ok()?))),
        spa::SPA_TYPE_Double => Some(float(
            f64::from_ne_bytes(body.get(..8)?.try_into().ok()?) as f32
        )),
        spa::SPA_TYPE_String => {
            if body.last() != Some(&0) {
                return None;
            }
            let text = CStr::from_bytes_until_nul(body).ok()?;
            Some(Value::String(text.to_string_lossy().into_owned()))
        }
        spa::SPA_TYPE_Rectangle => {
            let mut m = Map::new();
            m.insert("width".into(), u32_at(body, 0)?.into());
            m.insert("height".into(), u32_at(body, 4)?.into());
            Some(Value::Object(m))
        }
        spa::SPA_TYPE_Fraction => {
            let mut m = Map::new();
            m.insert("num".into(), u32_at(body, 0)?.into());
            m.insert("denom".into(), u32_at(body, 4)?.into());
            Some(Value::Object(m))
        }
        spa::SPA_TYPE_Array => array(types, body, depth + 1),
        spa::SPA_TYPE_Choice => choice(types, body, depth + 1),
        spa::SPA_TYPE_Object => object(types, body, depth + 1),
        spa::SPA_TYPE_Struct => Some(Value::Array(
            each_pod(body)
                .filter_map(|(kind, b)| value(types, kind, b, depth + 1))
                .collect(),
        )),
        _ => None,
    }
}

/// An array: its children all of one type and size, one after another, unpadded. Their ids are
/// named from the table under the first entry of the array's table, where there is one.
fn array(types: Option<Types>, body: &[u8], depth: usize) -> Option<Value> {
    let (size, kind, items) = header(body)?;
    let types = types.map(|t| t.entries().next().and_then(Types::of).unwrap_or(t));
    if size == 0 {
        return Some(Value::Array(Vec::new()));
    }
    Some(Value::Array(
        items
            .chunks_exact(size)
            .filter_map(|b| value(types, kind, b, depth))
            .collect(),
    ))
}

/// A choice: no choice is its one value; a range, a step, a list or flags are an object of
/// labelled values, as `pw-dump` labels them.
fn choice(types: Option<Types>, body: &[u8], depth: usize) -> Option<Value> {
    let choice = u32_at(body, 0)?;
    let (size, kind, values) = header(body.get(8..)?)?;
    if size == 0 {
        return None;
    }
    let mut items = values.chunks_exact(size);
    if choice == spa::SPA_CHOICE_None {
        return value(types, kind, items.next()?, depth);
    }
    let label = |index: usize| -> Option<String> {
        match (choice, index) {
            (_, 0) => Some("default".into()),
            (spa::SPA_CHOICE_Range, 1) | (spa::SPA_CHOICE_Step, 1) => Some("min".into()),
            (spa::SPA_CHOICE_Range, 2) | (spa::SPA_CHOICE_Step, 2) => Some("max".into()),
            (spa::SPA_CHOICE_Step, 3) => Some("step".into()),
            (spa::SPA_CHOICE_Enum, i) => Some(format!("alt{i}")),
            (spa::SPA_CHOICE_Flags, i) => Some(format!("flag{i}")),
            _ => None,
        }
    };
    if !matches!(
        choice,
        spa::SPA_CHOICE_Range | spa::SPA_CHOICE_Step | spa::SPA_CHOICE_Enum | spa::SPA_CHOICE_Flags
    ) {
        return None;
    }
    let mut m = Map::new();
    for (index, b) in items.by_ref().enumerate() {
        let Some(label) = label(index) else { break };
        if let Some(v) = value(types, kind, b, depth) {
            m.insert(label, v);
        }
    }
    Some(Value::Object(m))
}

/// An object: its type names the table its keys come from; each key's entry names the table
/// its value's ids come from.
fn object(types: Option<Types>, body: &[u8], depth: usize) -> Option<Value> {
    let object_type = u32_at(body, 0)?;
    let keys = match or_root(types).find(object_type) {
        Some(entry) => Types::of(entry),
        None => types,
    };
    let mut m = Map::new();
    let mut props = body.get(8..)?;
    // each property: its key, its flags, then a POD padded to 8
    while let Some(key) = u32_at(props, 0)
        && let Some((size, kind, rest)) = props.get(8..).and_then(header)
        && let Some(b) = rest.get(..size)
    {
        let entry = or_root(keys).find(key);
        let name = entry
            .map(short_name)
            .unwrap_or_else(|| format!("id-{key:08x}"));
        if let Some(v) = value(entry.and_then(Types::of), kind, b, depth) {
            m.insert(name, v);
        }
        props = rest.get(size.next_multiple_of(8)..).unwrap_or(&[]);
    }
    Some(Value::Object(m))
}

/// A parameter's name, as `pw-dump` writes it: `EnumFormat`, `Props` and the like.
pub fn param_name(id: u32) -> String {
    // SAFETY: a static table SPA defines and never changes.
    Types(unsafe { spa::spa_type_param })
        .find(id)
        .map(short_name)
        .unwrap_or_else(|| format!("id-{id:08x}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A struct holding `inner`, as SPA lays it out: its size, its type, its fields padded to 8.
    fn in_struct(inner: Vec<u8>) -> Vec<u8> {
        let mut pod = (inner.len() as u32).to_ne_bytes().to_vec();
        pod.extend(spa::SPA_TYPE_Struct.to_ne_bytes());
        pod.extend(inner);
        pod
    }

    /// An int: 4 bytes, padded to 8.
    fn int(v: i32) -> Vec<u8> {
        let mut pod = 4u32.to_ne_bytes().to_vec();
        pod.extend(spa::SPA_TYPE_Int.to_ne_bytes());
        pod.extend(v.to_ne_bytes());
        pod.extend([0; 4]);
        pod
    }

    fn nested(levels: usize) -> Vec<u8> {
        (0..levels).fold(int(7), |pod, _| in_struct(pod))
    }

    /// `levels` in from `v`, through the first of each list; None where there is none.
    fn down(mut v: &Value, levels: usize) -> Option<&Value> {
        for _ in 0..levels {
            v = v.as_array()?.first()?;
        }
        Some(v)
    }

    #[test]
    fn integration_pipewire_read_01_depth() {
        use crate::tokens::READ_DEPTH;
        // read-depth structs in: all read, the int inside
        let v = to_json(&nested(READ_DEPTH));
        assert_eq!(down(&v, READ_DEPTH), Some(&Value::from(7)));
        // one more: the deepest struct null, nothing in it read
        let v = to_json(&nested(READ_DEPTH + 1));
        assert_eq!(down(&v, READ_DEPTH), Some(&Value::Null));
        // nested without end, on a stack as the PipeWire thread's, Rust's own 2 MiB: read, not
        // overflowed
        let pod = nested(20_000);
        let read = std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(move || to_json(&pod).is_array())
            .unwrap()
            .join()
            .expect("read, its stack not overflowed");
        assert!(read);
    }
    use pipewire::spa::pod::serialize::PodSerializer;
    use pipewire::spa::pod::{self as p, Property, PropertyFlags};
    use pipewire::spa::utils::Id;
    use serde_json::json;
    use std::io::Cursor;

    fn bytes(value: &p::Value) -> Vec<u8> {
        PodSerializer::serialize(Cursor::new(Vec::new()), value)
            .unwrap()
            .0
            .into_inner()
    }

    /// A param's format written as `pw-dump` writes it (UI-ENGINE-INSPECT-02).
    #[test]
    fn ui_engine_inspect_02_a_format() {
        let format = p::Value::Object(p::Object {
            type_: spa::SPA_TYPE_OBJECT_Format,
            id: spa::SPA_PARAM_EnumFormat,
            properties: vec![
                Property {
                    key: spa::SPA_FORMAT_mediaType,
                    flags: PropertyFlags::empty(),
                    value: p::Value::Id(Id(spa::SPA_MEDIA_TYPE_audio)),
                },
                Property {
                    key: spa::SPA_FORMAT_AUDIO_rate,
                    flags: PropertyFlags::empty(),
                    value: p::Value::Int(48000),
                },
            ],
        });
        assert_eq!(
            to_json(&bytes(&format)),
            json!({ "mediaType": "audio", "rate": 48000 })
        );
    }
}
