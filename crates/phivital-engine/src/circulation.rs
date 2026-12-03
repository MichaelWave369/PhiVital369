//! Proposed JOYVEIN-compatible local *data* transport. Never a Reflex authority.
use phivital_core::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub from: String,
    pub to: String,
    pub plane: Plane,
    pub up: bool,
    pub latency_ms: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Packet {
    pub id: String,
    pub from: String,
    pub to: String,
    pub plane: Plane,
    pub sequence: u64,
    pub sent_ms: u64,
    pub received_ms: u64,
    pub integrity_ok: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Delivery {
    pub packet: Packet,
    pub status: String,
    pub route: Vec<String>,
    pub loss_count: u64,
    pub actuation_authority: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Mesh {
    pub modules: BTreeMap<String, bool>,
    pub links: Vec<Link>,
    pub history: VecDeque<Delivery>,
    sequences: BTreeMap<String, u64>,
    seen: BTreeSet<String>,
}
impl Mesh {
    pub fn demo() -> Self {
        let mut m = Self::default();
        for n in ["cortex", "relay", "sensor", "reflex"] {
            m.register(n).expect("fixed identifier");
        }
        for plane in [Plane::TriCord, Plane::HexCord, Plane::NineCord] {
            m.links.push(Link {
                from: "cortex".into(),
                to: "relay".into(),
                plane,
                up: true,
                latency_ms: 3,
            });
            m.links.push(Link {
                from: "relay".into(),
                to: if plane == Plane::TriCord {
                    "reflex"
                } else {
                    "sensor"
                }
                .into(),
                plane,
                up: true,
                latency_ms: 5,
            });
        }
        m
    }
    pub fn register(&mut self, id: &str) -> Result<()> {
        identifier(id)?;
        if self.modules.len() >= 64 && !self.modules.contains_key(id) {
            return Err("module limit".into());
        }
        self.modules.insert(id.into(), true);
        Ok(())
    }
    pub fn depart(&mut self, id: &str) -> Result<()> {
        let m = self.modules.get_mut(id).ok_or("module missing")?;
        *m = false;
        Ok(())
    }
    pub fn route(&self, from: &str, to: &str, plane: Plane) -> Option<Vec<String>> {
        if self.modules.get(from) != Some(&true) || self.modules.get(to) != Some(&true) {
            return None;
        }
        let mut queue = VecDeque::from([vec![from.to_owned()]]);
        let mut seen = BTreeSet::new();
        while let Some(path) = queue.pop_front() {
            let current = path.last()?;
            if current == to {
                return Some(path);
            }
            if !seen.insert(current.clone()) {
                continue;
            }
            for link in self.links.iter().filter(|l| l.up && l.plane == plane) {
                let next = if &link.from == current {
                    &link.to
                } else if &link.to == current {
                    &link.from
                } else {
                    continue;
                };
                if self.modules.get(next) == Some(&true) && !seen.contains(next) {
                    let mut p = path.clone();
                    p.push(next.clone());
                    queue.push_back(p);
                }
            }
        }
        None
    }
    pub fn deliver(&mut self, p: Packet) -> Result<Delivery> {
        for id in [&p.id, &p.from, &p.to] {
            identifier(id)?;
        }
        if self.seen.len() >= 8192 {
            return Err("transport replay window exhausted; explicit new epoch required".into());
        }
        let key = format!("{}:{:?}", p.from, p.plane);
        let previous = self.sequences.get(&key).copied();
        let route = self.route(&p.from, &p.to, p.plane).unwrap_or_default();
        let status = if self.seen.contains(&p.id) {
            "DUPLICATE"
        } else if previous.is_some_and(|seq| p.sequence <= seq) {
            "OUT_OF_ORDER"
        } else if p.received_ms < p.sent_ms {
            "CLOCK_DISCONTINUITY"
        } else if !p.integrity_ok {
            "INTEGRITY_FAILURE"
        } else if route.is_empty() {
            "PARTITION"
        } else if p.received_ms - p.sent_ms > 5000 {
            "STALE"
        } else {
            "DELIVERED"
        };
        let loss_count = previous.map_or(0, |seq| p.sequence.saturating_sub(seq).saturating_sub(1));
        if !matches!(status, "DUPLICATE" | "OUT_OF_ORDER") {
            self.seen.insert(p.id.clone());
            self.sequences.insert(key, p.sequence);
        }
        let d = Delivery {
            packet: p,
            status: status.into(),
            route,
            loss_count,
            actuation_authority: "NONE".into(),
        };
        if self.history.len() >= 128 {
            self.history.pop_front();
        }
        self.history.push_back(d.clone());
        Ok(d)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn packet(seq: u64) -> Packet {
        Packet {
            id: format!("p{seq}"),
            from: "cortex".into(),
            to: "sensor".into(),
            plane: Plane::HexCord,
            sequence: seq,
            sent_ms: 1000,
            received_ms: 1008,
            integrity_ok: true,
        }
    }
    #[test]
    fn loss_duplicates_and_reordering() {
        let mut m = Mesh::demo();
        assert_eq!(m.deliver(packet(1)).unwrap().status, "DELIVERED");
        assert_eq!(m.deliver(packet(1)).unwrap().status, "DUPLICATE");
        assert_eq!(m.deliver(packet(4)).unwrap().loss_count, 2);
        assert_eq!(m.deliver(packet(2)).unwrap().status, "OUT_OF_ORDER");
    }
    #[test]
    fn partition_reconnect_and_reflex_isolation() {
        let mut m = Mesh::demo();
        assert!(m.route("cortex", "reflex", Plane::TriCord).is_some());
        for l in &mut m.links {
            if l.plane == Plane::TriCord {
                l.up = false;
            }
        }
        assert!(m.route("cortex", "reflex", Plane::TriCord).is_none());
        assert!(m.route("cortex", "sensor", Plane::HexCord).is_some());
        m.depart("relay").unwrap();
        assert_eq!(m.deliver(packet(1)).unwrap().status, "PARTITION");
        m.register("relay").unwrap();
        assert_eq!(m.deliver(packet(2)).unwrap().status, "DELIVERED");
    }
    #[test]
    fn stale_and_clock() {
        let mut m = Mesh::demo();
        let mut p = packet(1);
        p.received_ms = 999;
        assert_eq!(m.deliver(p).unwrap().status, "CLOCK_DISCONTINUITY");
        let mut p = packet(2);
        p.received_ms = 9000;
        assert_eq!(m.deliver(p).unwrap().status, "STALE");
    }
}
