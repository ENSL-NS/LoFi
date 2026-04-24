use retina_core::config::load_config;
use retina_core::Runtime;
use retina_core::Mbuf;

use retina_core::rte_lcore_id;

pub mod subscriptions;

use crate::subscriptions::raw::RawConnection;
use crate::subscriptions::stats::Connection;
use crate::subscriptions::nprint::nprint::Nprint;
use crate::subscriptions::features::LoFeatures;

use ort::session::Session;
use ort::value::Tensor;
use pnet::packet::ethernet::EthernetPacket;
use pnet::packet::ipv4::Ipv4Packet;
use pnet::packet::Packet;
use pnet::packet::tcp::TcpPacket;
use pnet::packet::udp::UdpPacket;


use anyhow::Result;
use clap::{Parser,ValueEnum};

use std::path::PathBuf;
use std::time::Duration;
use std::sync::Mutex;
use std::cell::RefCell;
use std::cell::UnsafeCell;

use std::sync::Arc;
use moka::sync::SegmentedCache;
use moka::{
    ops::compute::{CompResult, Op},
};

#[derive(Debug, Clone, ValueEnum)]
pub enum FeatureType {
    Nprint,
    Raw,
    Connection,
}

#[derive(Parser, Debug)]
struct Args {
    #[clap(short, long, value_name = "FILE")]
    config: PathBuf,
    #[clap(short, long, value_name = "FILE")]
    model_path: PathBuf,
    #[clap(short, long, value_enum)]
    feature: FeatureType,
    #[clap(short, long, default_value_t = 1)]
    nb_pkt: usize,
}

thread_local! {
    static MODEL: UnsafeCell<Option<Session>> = UnsafeCell::new(None);
    static CORE_ID: RefCell<u16> = RefCell::new( unsafe { rte_lcore_id() } as u16);
}

fn main() -> Result<()> {
    env_logger::init();
    let args = Args::parse();

    let config = load_config(&args.config);
    let hash_set_conn_accept: SegmentedCache<(u32,u32,u16,u16),()> = SegmentedCache::new(10_000_000,8);
    let hash_set_conn_deny: SegmentedCache<(u32,u32,u16,u16),()> = SegmentedCache::new(10_000_000,8);
    let hash_set_ip: SegmentedCache<u32,()> = SegmentedCache::new(2_u64.pow(32) as u64,8);
    let hashmap: SegmentedCache<(u32,u32,u16,u16),Subscription> = SegmentedCache::builder(8).max_capacity(10_000_000).time_to_live(Duration::from_secs(30*60)).build();

    let init = || {
        init_thread_locals(&args.model_path);
    };

    let callback = |frame:Mbuf| {
        ml_filter(frame.data(),&args.feature,&hashmap,&hash_set_conn_accept,&hash_set_conn_deny,&hash_set_ip, args.nb_pkt)
    };
    let mut runtime = Runtime::new(config.clone(), callback, init)?;
    runtime.run();
    Ok(())
}

#[inline]
pub fn init_thread_locals(model_path:&PathBuf) {
    MODEL.with(|model| {
        let session = Session::builder()
            .unwrap()
            .with_inter_threads(1)
            .unwrap()
            .with_intra_threads(1)
            .unwrap()
            .commit_from_file(model_path)
            .unwrap();
        let model = unsafe { &mut *model.get() };
        *model = Some(session);
    });
}

#[inline]
pub fn ml_filter(frame:&[u8],feature_type: &FeatureType, hash_map:&SegmentedCache<(u32,u32,u16,u16), Subscription>,hash_set_conn_accept: &SegmentedCache<(u32,u32,u16,u16),()>,hash_set_conn_deny: &SegmentedCache<(u32,u32,u16,u16),()>,hash_set_ip: &SegmentedCache<u32,()>,nb_pkt:usize){
    let mut src:u32 =  0;
    let mut dst:u32 = 0;
    let mut port_src = 0;
    let mut port_dst = 0;
    if let Some(ethernet) = EthernetPacket::new(frame) {
        if let Some(ip) = Ipv4Packet::new(ethernet.payload()) {
            dst = ip.get_destination().into();
            src = ip.get_source().into();
            if let Some(tcp) = TcpPacket::new(ip.payload()){
                port_src = tcp.get_source();
                port_dst = tcp.get_destination();
            } else if let Some(udp) = UdpPacket::new(ip.payload()){
                port_src = udp.get_source();
                port_dst = udp.get_destination();
            }
        } else {
            eprintln!("Failed to parse IPv4 packet.");
        }
    } else {
        eprintln!("Failed to parse Ethernet packet.");
    }
    let conn_hash= 
    if src > dst {
        (src,dst,port_src,port_dst)
    } else {
        (dst,src,port_dst,port_src)
    };    
    if hash_set_conn_accept.get(&conn_hash).is_some() {
        accept_pkt(frame) // pass to the rest of the pipeline
    } else {
        if hash_set_conn_deny.get(&conn_hash).is_some() {
            () // Drop
        } else {
            let hash = dst;
            if hash_set_ip.get(&hash).is_some() {
                hash_set_conn_accept.insert(conn_hash,());
                hash_map.invalidate(&conn_hash);
            } else {
                let _ :Result<CompResult<(u32,u32,u16,u16), Subscription>, ()> = hash_map
                    .entry_by_ref(&conn_hash)
                    .and_try_compute_with(|maybe_entry| {
                        if let Some(entry) = maybe_entry {
                            let mutex_features = entry.into_value();
                            let mut features = mutex_features.data.lock().unwrap();
                            features.add(frame);
                            if features.count() >= nb_pkt {
                                let numbers = features.print();
                                MODEL.with(|model| {
                                    if let Some(model_option) = unsafe { &mut *model.get() }
                                    {
                                        let tensor = Tensor::from_array((
                                            [1, nb_pkt as usize * features.len()],
                                            numbers.into_boxed_slice(),
                                        ))
                                            .unwrap();
                                        let ort_input = ort::inputs![tensor].unwrap();
                                        let outputs = model_option.run(ort_input).unwrap();
                                        if outputs[0]
                                            .try_extract_tensor::<i64>()
                                            .unwrap()
                                            .as_slice()
                                            .unwrap()[0] == 1 {
                                            hash_set_ip.insert(mutex_features.destination,());
                                            hash_set_conn_accept.insert(conn_hash,());
                                            accept_pkt(frame)
                                        }else {
                                            hash_set_conn_deny.insert(conn_hash,());
                                        }
                                    }
                                });
                                Ok(Op::Remove)
                            } else {
                                drop(features);
                                Ok(Op::Put(mutex_features))
                            }
                        } else {
                            let packet: Arc<Mutex<dyn LoFeatures>> = match feature_type {
                                FeatureType::Nprint    => Arc::new(Mutex::new(Nprint::new(frame))),
                                FeatureType::Raw        => Arc::new(Mutex::new(RawConnection::new(frame))),
                                FeatureType::Connection => Arc::new(Mutex::new(Connection::new(frame))),
                            };
                            let packet_lock = packet.lock().unwrap();
                            if packet_lock.count() >= nb_pkt {
                                let numbers = packet_lock.print();
                                MODEL.with(|model| {
                                    if let Some(model_option) = unsafe { &mut *model.get() }
                                    {
                                        let tensor = Tensor::from_array((
                                            [1usize, packet_lock.len()],
                                            numbers.into_boxed_slice(),
                                        )).unwrap();
                                        let ort_input = ort::inputs![tensor].unwrap();
                                        let outputs = model_option.run(ort_input).unwrap();
                                        if outputs[0]
                                            .try_extract_tensor::<i64>()
                                            .unwrap()
                                            .as_slice()
                                            .unwrap()[0] == 1 {
                                            hash_set_ip.insert(hash,());
                                            hash_set_conn_accept.insert(conn_hash,());
                                            accept_conn(frame);
                                        }else {
                                            hash_set_conn_deny.insert(conn_hash,());
                                        }
                                    }
                                });
                                Ok(Op::Nop)
                            } else {
                                drop(packet_lock);
                                Ok(Op::Put(Subscription{
                                    data:packet,
                                    destination:hash,
                                    //last_update:Instant::now()
                                }))
                            }
                        }
                    });               
            }
        }
    }
} 

#[inline]
fn accept_pkt(_data:&[u8]){
    increment();
    ()
}

#[inline]
fn accept_conn(_data:&[u8]){
    ()
}
#[derive(Debug,Clone)]
pub struct Subscription{
    data : Arc<Mutex<dyn LoFeatures>>,
    destination: u32,
    //last_update: Instant,
}
static mut COUNTER: i32 = 0;
fn increment() {
    unsafe {
        COUNTER += 1;
    }
}

