//! Zen Pulse Stage 2: device graph module.
//!
//! Defines `DeviceKind`, `DeviceNode`, and `DeviceGraph` — an in-memory
//! topology of connected OS devices driven by `core_telemetry::DeviceEvent`.
//! Pure `std`, zero external dependencies.

use core_telemetry::DeviceEvent;

/// Kind of a connected device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeviceKind {
    Display,
    Input,
    Storage,
    Audio,
    Network,
    Other,
}

impl std::fmt::Display for DeviceKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeviceKind::Display => write!(f, "display"),
            DeviceKind::Input => write!(f, "input"),
            DeviceKind::Storage => write!(f, "storage"),
            DeviceKind::Audio => write!(f, "audio"),
            DeviceKind::Network => write!(f, "network"),
            DeviceKind::Other => write!(f, "other"),
        }
    }
}

/// A single connected device node in the graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceNode {
    pub id: String,
    pub name: String,
    pub kind: DeviceKind,
    pub connected: bool,
}

impl DeviceNode {
    pub fn new(id: impl Into<String>, name: impl Into<String>, kind: DeviceKind) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            connected: true,
        }
    }
}

/// In-memory graph of connected devices.
#[derive(Debug, Clone, Default)]
pub struct DeviceGraph {
    nodes: Vec<DeviceNode>,
}

impl DeviceGraph {
    /// Create an empty graph.
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply a `DeviceEvent` to the graph. Returns `true` if the graph changed.
    pub fn apply_event(&mut self, event: DeviceEvent) -> bool {
        match event {
            DeviceEvent::Connected(info) => {
                let kind = match info.kind.as_str() {
                    "display" => DeviceKind::Display,
                    "input" => DeviceKind::Input,
                    "storage" => DeviceKind::Storage,
                    "audio" => DeviceKind::Audio,
                    "network" => DeviceKind::Network,
                    _ => DeviceKind::Other,
                };
                if self.nodes.iter().any(|n| n.id == info.id) {
                    // Already known; mark connected.
                    let changed = self
                        .nodes
                        .iter_mut()
                        .find(|n| n.id == info.id)
                        .map(|n| {
                            if !n.connected {
                                n.connected = true;
                                true
                            } else {
                                false
                            }
                        })
                        .unwrap_or(false);
                    return changed;
                }
                self.nodes.push(DeviceNode::new(info.id, info.name, kind));
                true
            }
            DeviceEvent::Disconnected(id) => {
                let mut changed = false;
                if let Some(pos) = self.nodes.iter().position(|n| n.id == id) {
                    if self.nodes[pos].connected {
                        self.nodes[pos].connected = false;
                        changed = true;
                    }
                }
                changed
            }
            DeviceEvent::DisplayChanged => false,
        }
    }

    /// Snapshot of currently connected nodes.
    pub fn snapshot(&self) -> Vec<DeviceNode> {
        self.nodes.iter().filter(|n| n.connected).cloned().collect()
    }

    /// Count of connected nodes grouped by kind.
    pub fn count_by_kind(&self) -> Vec<(DeviceKind, usize)> {
        let mut counts: std::collections::HashMap<DeviceKind, usize> =
            std::collections::HashMap::new();
        for n in self.snapshot() {
            *counts.entry(n.kind).or_insert(0) += 1;
        }
        let mut out: Vec<(DeviceKind, usize)> = counts.into_iter().collect();
        out.sort_by_key(|(_, c)| std::cmp::Reverse(*c));
        out
    }

    /// Total number of connected nodes.
    pub fn len(&self) -> usize {
        self.snapshot().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_telemetry::DeviceInfo;

    fn device(id: &str, name: &str, kind: DeviceKind) -> DeviceInfo {
        DeviceInfo {
            id: id.to_string(),
            name: name.to_string(),
            kind: kind.to_string(),
        }
    }

    #[test]
    fn connect_and_snapshot() {
        let mut g = DeviceGraph::new();
        assert!(g.is_empty());
        assert!(g.apply_event(DeviceEvent::Connected(device("d1", "Screen", DeviceKind::Display))));
        assert_eq!(g.len(), 1);
        let snap = g.snapshot();
        assert_eq!(snap.len(), 1);
        assert_eq!(snap[0].name, "Screen");
    }

    #[test]
    fn disconnect_marks_not_connected() {
        let mut g = DeviceGraph::new();
        g.apply_event(DeviceEvent::Connected(device("d1", "Screen", DeviceKind::Display)));
        assert!(g.apply_event(DeviceEvent::Disconnected("d1".to_string())));
        assert_eq!(g.len(), 0);
        // Disconnecting again is a no-op.
        assert!(!g.apply_event(DeviceEvent::Disconnected("d1".to_string())));
    }

    #[test]
    fn reconnect_after_disconnect() {
        let mut g = DeviceGraph::new();
        g.apply_event(DeviceEvent::Connected(device("d1", "Screen", DeviceKind::Display)));
        g.apply_event(DeviceEvent::Disconnected("d1".to_string()));
        assert!(g.apply_event(DeviceEvent::Connected(device("d1", "Screen", DeviceKind::Display))));
        assert_eq!(g.len(), 1);
    }

    #[test]
    fn count_by_kind() {
        let mut g = DeviceGraph::new();
        g.apply_event(DeviceEvent::Connected(device("d1", "S1", DeviceKind::Display)));
        g.apply_event(DeviceEvent::Connected(device("d2", "S2", DeviceKind::Display)));
        g.apply_event(DeviceEvent::Connected(device("d3", "K1", DeviceKind::Input)));
        let counts: std::collections::HashMap<DeviceKind, usize> =
            g.count_by_kind().into_iter().collect();
        assert_eq!(counts.get(&DeviceKind::Display), Some(&2));
        assert_eq!(counts.get(&DeviceKind::Input), Some(&1));
    }

    #[test]
    fn display_changed_is_noop() {
        let mut g = DeviceGraph::new();
        assert!(!g.apply_event(DeviceEvent::DisplayChanged));
        assert!(g.is_empty());
    }
}
