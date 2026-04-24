use core::net::Ipv4Addr;
use pnet::packet::ipv4::Ipv4Packet;
use crate::subscriptions::features::LoFeatures;

#[derive(Debug)]
pub struct Packet {
    size: usize,
    direction: Direction,
}

#[derive(Debug)]
#[repr(u8)]
pub enum Direction {
    Up=0,
    Down=1,
}

#[derive(Debug)]
pub struct Connection {
    packets: Vec<Packet>,
    ip_source: Ipv4Addr,
    pub nb_pkt: usize
}

impl LoFeatures for Connection {
    fn new(packet: &[u8]) -> Connection {
        let source = Ipv4Packet::new(packet).expect("Not an Ipv4 packet").get_source();
        Connection {
            packets: vec![Packet::new(packet, source)],
            ip_source: source,
            nb_pkt:1
        }
    }

    fn add(&mut self, packet: &[u8]) {
        self.packets.push(Packet::new(packet, self.ip_source));
        self.nb_pkt +=1
    }

    fn print(&self) -> Vec<f32> {
        let mut output = vec![];
        for packet in &self.packets {
            output.push(match packet.direction {
                Direction::Up => 0.0,
                Direction::Down => 1.0,
            });
            output.push(packet.size as f32);
        }
        output
    }
    fn count(&self) -> usize {
        self.nb_pkt
    }
    fn len(&self) -> usize {
        Packet::LEN
    }

}

impl Packet {
    pub const LEN:usize=2;
    fn new(packet: &[u8], source: Ipv4Addr) -> Packet {
        Packet {
            size: packet.len(),
            direction: if Ipv4Packet::new(packet).expect("Not an Ipv4 packet").get_source() == source {
                Direction::Up
            } else {
                Direction::Down
            },
        }
    }
}
