use std::{
    io::{Read, Write},
    net::TcpStream,
    sync::{Arc, Mutex},
};

enum Mode {
    Connect,
    Listen,
}

fn connect_mode(addr: &str) {
    let stream = TcpStream::connect(&addr).unwrap();
    stream.set_nonblocking(true).unwrap();
    let stream = Arc::new(Mutex::new(stream));
    println!("connected to '{addr}'");

    let read_thread = {
        let stream = stream.clone();
        std::thread::spawn(move || {
            let stdin = std::io::stdin();
            let mut buf = String::new();
            loop {
                stdin.read_line(&mut buf).unwrap();
                let mut stream = stream.lock().unwrap();
                stream.write_all(buf.as_bytes()).unwrap();
            }
        })
    };
    let write_thread = {
        let stream = stream.clone();
        std::thread::spawn(move || {
            let mut buffer = String::new();
            loop {
                let mut stream = stream.lock().unwrap();
                match stream.read_to_string(&mut buffer) {
                    Ok(_) => {}
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {}
                    rest => {
                        rest.unwrap();
                    }
                };
            }
        })
    };

    read_thread.join();
    write_thread.join();
}
fn main() {
    let mut args = std::env::args();
    args.next();
    if args.len() != 3 {
        println!("expected 3 args: nc [listen|connect] [hostname] [port]")
    }
    let mode = args.next().unwrap();
    let mode = match mode.to_lowercase().as_str() {
        "listen" => Mode::Listen,
        "connect" => Mode::Connect,
        wrong => panic!("expected 'listen' | 'mode', got '{wrong}'"),
    };
    let hostname = args.next().unwrap();
    let port = args.next().unwrap().parse::<u16>().unwrap();

    let addr = format!("{hostname}:{port}");

    match mode {
        Mode::Connect => connect_mode(&addr),
        Mode::Listen => todo!(),
    }
}
