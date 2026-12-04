//! What is selected or found, and what follows from it: what stays as it is, what turns
//! `selected`, what is dimmed (UI-ENGINE-SELECT-01..03, BEHAVIOR-ENGINE-FIND-02).

use crate::model::Graph;
use std::collections::BTreeSet;

/// One thing at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    Node(u32),
    Port(u32),
    Link(u32),
}

/// How the graph looks for a selection or a search.
#[derive(Clone, Debug, Default)]
pub struct Focus {
    /// Anything dimmed at all: nothing is, with nothing selected or found.
    pub dimming: bool,
    /// Nodes left as they are.
    pub kept: BTreeSet<u32>,
    /// Links left as they are, not turned `selected`.
    pub kept_links: BTreeSet<u32>,
    /// Links in `selected`, thicker, over the blocks.
    pub chosen_links: BTreeSet<u32>,
    /// The selected node: its frame and its ports' dots in `selected`.
    pub chosen_node: Option<u32>,
    /// Selected ports: their pills in `selected`, over the frame's line.
    pub chosen_ports: BTreeSet<u32>,
}

impl Focus {
    pub fn dimmed(&self, node: u32) -> bool {
        self.dimming && !self.kept.contains(&node)
    }

    pub fn link_dimmed(&self, link: u32) -> bool {
        self.dimming && !self.kept_links.contains(&link) && !self.chosen_links.contains(&link)
    }

    /// A group's or a driver's frame: dimmed unless it holds a node left as it is.
    pub fn frame_dimmed(&self, members: &[u32]) -> bool {
        self.dimming && !members.iter().any(|m| self.kept.contains(m))
    }

    /// What a selection leaves as it is and turns `selected`.
    pub fn of_selection(graph: &Graph, selection: Selection) -> Focus {
        let mut f = Focus {
            dimming: true,
            ..Focus::default()
        };
        match selection {
            // the node, every link of it in `selected`, the nodes it is linked to as they are
            Selection::Node(n) => {
                f.chosen_node = Some(n);
                f.kept.insert(n);
                for l in graph
                    .links
                    .values()
                    .filter(|l| l.output_node == n || l.input_node == n)
                {
                    f.chosen_links.insert(l.id);
                    f.kept.extend([l.output_node, l.input_node]);
                }
            }
            // the port in `selected`; its node, its links and the nodes they reach as they are
            Selection::Port(p) => {
                f.chosen_ports.insert(p);
                if let Some(port) = graph.ports.get(&p) {
                    f.kept.insert(port.node);
                }
                for l in graph
                    .links
                    .values()
                    .filter(|l| l.output_port == p || l.input_port == p)
                {
                    f.kept_links.insert(l.id);
                    f.kept.extend([l.output_node, l.input_node]);
                }
            }
            // the link in `selected`, the ports at its ends as selected ports, its two nodes as they are
            Selection::Link(l) => {
                if let Some(link) = graph.links.get(&l) {
                    f.chosen_links.insert(l);
                    f.chosen_ports.extend([link.output_port, link.input_port]);
                    f.kept.extend([link.output_node, link.input_node]);
                }
            }
        }
        f
    }

    /// What a search leaves as it is: the nodes that match (BEHAVIOR-ENGINE-FIND-02).
    pub fn of_search(matches: &[u32]) -> Focus {
        Focus {
            dimming: true,
            kept: matches.iter().copied().collect(),
            ..Focus::default()
        }
    }
}

/// Nodes on the graph whose block shows what is typed, whatever the case: in its name, its
/// id, its media class or what it carries; in the order of their ids (BEHAVIOR-ENGINE-FIND-02).
pub fn find(graph: &Graph, shown: impl Iterator<Item = u32>, typed: &str) -> Vec<u32> {
    let typed = typed.to_lowercase();
    if typed.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<u32> = shown
        .filter(|id| {
            let Some(n) = graph.nodes.get(id) else {
                return false;
            };
            let shows = [
                n.name.clone(),
                Some(n.id.to_string()),
                n.class.clone(),
                n.carries.clone(),
            ];
            shows
                .iter()
                .flatten()
                .any(|s| s.to_lowercase().contains(&typed))
        })
        .collect();
    found.sort_unstable();
    found
}
