//! The parameters of nodes, ports and devices, asked for as `pw-dump` asks: when an object's info
//! says one has changed, it is asked for again, then PipeWire is synced; once the sync is done,
//! all of it has come, and the list replaces the old one at once, so nothing reads half a list
//! (UI-ENGINE-INSPECT-02, BEHAVIOR-ENGINE-INSPECT-05).

use super::pod;
use pipewire::spa::param::{ParamInfo, ParamInfoFlags};
use serde_json::Value;
use std::collections::HashMap;

/// A parameter asked for: what has come so far, and the sync after which it is all in.
struct Asked {
    sync: i32,
    values: Vec<Value>,
}

#[derive(Default)]
pub struct Params {
    /// Each object's parameters' flags as last told: one whose flags change has changed
    /// (as `pw_node_info_update` sees it).
    flags: HashMap<u32, HashMap<u32, u32>>,
    asked: HashMap<(u32, u32), Asked>,
    /// How many times each object's info has told a parameter changed.
    told: HashMap<(u32, u32), u64>,
}

/// A parameter that changed, and whether it can be read.
pub struct Changed {
    pub id: u32,
    pub readable: bool,
}

impl Params {
    /// The parameters an object's info lists that are new or whose flags changed.
    pub fn changed(&mut self, object: u32, infos: &[ParamInfo]) -> Vec<Changed> {
        let known = self.flags.entry(object).or_default();
        let mut changed = Vec::new();
        for info in infos {
            let (id, flags) = (info.id().as_raw(), info.flags());
            if known.insert(id, flags.bits()) != Some(flags.bits()) {
                *self.told.entry((object, id)).or_default() += 1;
                changed.push(Changed {
                    id,
                    readable: flags.contains(ParamInfoFlags::READ),
                });
            }
        }
        changed
    }

    /// A parameter asked for again; its values come before the sync `sync` is done.
    pub fn ask(&mut self, object: u32, id: u32, sync: i32) {
        self.asked.insert(
            (object, id),
            Asked {
                sync,
                values: Vec::new(),
            },
        );
    }

    /// One value of a parameter asked for.
    pub fn arrived(&mut self, object: u32, id: u32, value: &[u8]) {
        if let Some(asked) = self.asked.get_mut(&(object, id)) {
            asked.values.push(pod::to_json(value));
        }
    }

    /// The sync `sync` is done: the parameters it completes, whole, by object. What came for
    /// those asked again later was an older answer, and is dropped.
    pub fn done(&mut self, sync: i32) -> Vec<(u32, u32, Vec<Value>)> {
        let complete: Vec<(u32, u32)> = self
            .asked
            .iter()
            .filter(|(_, a)| a.sync == sync)
            .map(|(k, _)| *k)
            .collect();
        for asked in self.asked.values_mut() {
            if asked.sync != sync {
                asked.values.clear();
            }
        }
        complete
            .into_iter()
            .filter_map(|k| self.asked.remove(&k).map(|a| (k.0, k.1, a.values)))
            .collect()
    }

    /// How many times an object's info has told a parameter changed: two counts apart, it told
    /// so between them.
    pub fn told(&self, object: u32, id: u32) -> u64 {
        self.told.get(&(object, id)).copied().unwrap_or(0)
    }

    /// Whether a parameter is asked for and not all in yet.
    pub fn pending(&self, object: u32, id: u32) -> bool {
        self.asked.contains_key(&(object, id))
    }

    /// An object gone.
    pub fn forget(&mut self, object: u32) {
        self.flags.remove(&object);
        self.asked.retain(|(o, _), _| *o != object);
        self.told.retain(|(o, _), _| *o != object);
    }
}
