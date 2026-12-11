//! How PipeWire's objects become what Patchcord shows (`spec/model/graph.md`).

mod devices;
mod graph;
mod objects;
mod order;

pub use devices::{Choice, Device, DeviceNode, Way, defaults, devices};
pub use graph::{Direction, Graph, Link, Media, Node, Origin, Port, Told};
pub use objects::{Kind, Object, Objects, short_type};
pub use order::{NamePart, name_parts};
