use crate::protocol::Monitor;
use serde_json::{json, Value};
use std::{collections::VecDeque, net::SocketAddr};

// Batasi memori untuk verifikasi simulator lokal. Riwayat monitor tetap global.
const MAX_PEERS: usize = 128;
#[derive(Default)]
struct Receipt {
    push: u64,
    pull: u64,
    total: u64,
    rates: Vec<String>,
}
#[derive(Default)]
pub struct State {
    pub monitor: Monitor,
    pub simulations: VecDeque<(SocketAddr, std::time::Instant)>,
    peers: VecDeque<(SocketAddr, Receipt)>,
}
impl State {
    pub fn receive(&mut self, peer: SocketAddr, data: &[u8], time: u64) -> Option<[u8; 4]> {
        let before = self.monitor.total();
        let ack = self.monitor.receive(data, time)?;
        if peer.ip().is_loopback() {
            let mut record = self
                .peers
                .iter()
                .position(|(addr, _)| *addr == peer)
                .and_then(|i| self.peers.remove(i))
                .map(|(_, r)| r)
                .unwrap_or_default();
            let count = self.monitor.total() - before;
            if ack[3] == 4 {
                record.pull += 1;
            } else {
                record.push += 1;
            }
            record.total += count;
            if count > 0 {
                record.rates = self.monitor.latest_rates(count.min(2) as usize);
            }
            self.peers.push_front((peer, record));
            self.peers.truncate(MAX_PEERS);
        }
        Some(ack)
    }
    pub fn receipt(&self, peer: SocketAddr) -> Value {
        if let Some((_, r)) = self.peers.iter().find(|(addr, _)| *addr == peer) {
            json!({"pull":r.pull,"push":r.push,"total":r.total,"rates":r.rates})
        } else {
            json!({"pull":0,"push":0,"total":0,"rates":[]})
        }
    }
}
