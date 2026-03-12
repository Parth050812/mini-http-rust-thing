use std::io::{Read,Write};
use std::net::TcpStream;
use crate::response;
pub fn handle(mut stream:TcpStream){
    let mut buffer = [0; 1024];
    stream.read(&mut buffer).unwrap();
    let request = String::from_utf8_lossy(&buffer);
    let first_line = request.lines().next().unwrap_or("");
    println!("Request = {}",first_line);
    let response = if first_line.contains("GET / "){
        response::ok("<h1>Welcome to rust server</h1>")
    }
    else if first_line.contains("GET /hello "){
        response::ok("<h1>Hello from rust server</h1>")
    }
    else if first_line.contains("GET /about "){
        response::ok("<h1>Built it with scratch man not safe at all</h1>")
    }
    else{
        response::not_found()
    };
    stream.write(response.as_bytes()).unwrap();
    stream.flush().unwrap();    
}