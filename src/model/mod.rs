//! How PipeWire's objects become what Patchcord shows (`spec/model/graph.md`).

mod graph;
mod objects;

pub use graph::{Direction, Graph, Link, Media, Node, Origin, Port, Told};
pub use objects::{Kind, Object, Objects, short_type};
