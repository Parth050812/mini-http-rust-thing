// src/main.rs
mod handler;
mod response;

use std::net::TcpListener;
use std::thread;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("🚀 Server running at http://127.0.0.1:7878");
    println!("Routes:");
    println!("  http://127.0.0.1:7878/");
    println!("  http://127.0.0.1:7878/hello");
    println!("  http://127.0.0.1:7878/about");

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        thread::spawn(|| {
            handler::handle(stream);
        });
    }
}