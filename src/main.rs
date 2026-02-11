// Copyright (c) 2016 Brandon Thomas <bt@brand.io>, <echelon@gmail.com>
// A OpenGL emulator/visualizer for the EtherDream laser projector DAC.
// See http://ether-dream.com/protocol.html

extern crate byteorder;
extern crate clap;
extern crate glium_graphics;
extern crate graphics;
extern crate ilda;
extern crate piston;

mod dac;
mod error;
mod pipeline;
mod protocol;
mod render;

use clap::Parser;
use dac::Dac;
use pipeline::Pipeline;
use protocol::Broadcast;
use protocol::DacStatus;
use render::gl_window;
use std::net::IpAddr;
use std::net::Ipv4Addr;
use std::net::SocketAddr;
use std::net::UdpSocket;
use std::sync::Arc;
use std::thread;
use std::thread::sleep;
use std::time::Duration;

const TCP_PORT: u16 = 7765;
const UDP_PORT: u16 = 7654;

/// Program runtime options
#[derive(Parser, Clone, Debug)]
#[command(version, about, long_about=None)]
pub struct RuntimeOpts {
    /// Print debugging information to STDOUT,
    /// eg. each message in the client/server protocol.
    #[arg(long = "debug", short = 'd', default_value_t = false)]
    pub debug_protocol: bool,

    /// Don't spawn a GUI.
    /// Turns offf the GUI
    #[arg(long, default_value_t = false)]
    pub headless: bool,

    /// Size of rendered points.
    /// Changes size of drawn points
    #[arg(long = "point", default_value_t = 1.0)]
    pub point_size: f64,
}

fn main() {
    let args = RuntimeOpts::parse();

    let pipeline = Arc::new(Pipeline::new());
    let pipeline2 = pipeline.clone();

    let dac = Dac::new(&args, pipeline.clone());

    thread::spawn(|| broadcast_thread());
    thread::spawn(move || dac.run());
    thread::spawn(move || pipeline.process());

    gl_window(pipeline2, &args);
}

/// Send a UDP broadcast announcing the EtherDream to the network.
fn broadcast_thread() {
    let socket = UdpSocket::bind("127.0.0.1:7583").unwrap();
    socket.set_broadcast(true).unwrap();

    let multicast_ip = Ipv4Addr::new(255, 255, 255, 255);
    let multicast_socket = SocketAddr::new(IpAddr::V4(multicast_ip), UDP_PORT);

    let broadcast = Broadcast {
        mac_address: vec![1, 2, 3, 4, 5, 255],
        hw_revision: 9000,
        sw_revision: 8000,
        buffer_capacity: 1000,
        max_point_rate: 1234567890,
        status: DacStatus {
            protocol: 1,
            light_engine_state: 2,
            playback_state: 3,
            source: 4,
            light_engine_flags: 5,
            playback_flags: 6,
            source_flags: 7,
            buffer_fullness: 8,
            point_rate: 9,
            point_count: 10,
        },
    };

    loop {
        sleep(Duration::from_secs(1));
        socket
            .send_to(&broadcast.serialize(), multicast_socket)
            .unwrap();
    }
}
