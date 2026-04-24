use crate::subscriptions::features::LoFeatures;

#[derive(Debug)]
pub struct RawConnection {
    data: Vec<[u8;1518]>,
    pub nb_pkt:usize
}

impl LoFeatures for RawConnection {
    fn new(packet: &[u8]) -> RawConnection {
        let data = packet.to_vec();
        let mut padded_array = [0u8; 1518];
        padded_array[..data.len()].copy_from_slice(&data);
        RawConnection {
            data: vec![padded_array],
            nb_pkt:1
        }
    }

    fn add(&mut self, packet: &[u8]) {
        let data = packet.to_vec();
        let mut padded_array = [0u8; 1518];
        padded_array[..data.len()].copy_from_slice(&data);
        self.data.push(padded_array);
        self.nb_pkt+=1
    }

    fn print(&self) -> Vec<f32> {
        let mut output = vec![];
        for header in &self.data {
            output.extend(header.iter().map(|&x| x as f32));
        }        
        output
    }
    fn count(&self) -> usize {
        self.nb_pkt
    }
    fn len(&self) -> usize {
        RawConnection::LEN
    }
}

impl RawConnection{
    pub const LEN:usize=1518;
}
