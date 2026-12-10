// Week 14 - Experiment 20: Multithreaded web server using Rust (std only)
// Run with Cargo:  cargo run --bin ex20_multithreaded_web_server
// Run with rustc:  rustc week14/ex20_multithreaded_web_server.rs -o /tmp/ex20 && /tmp/ex20
//
// Then, from another terminal:   curl http://127.0.0.1:8080/
// Stop the server with Ctrl+C.
//
// This uses only the standard library (std::net + std::thread), so no
// extra crates are needed in Cargo.toml - the `hyper` dependency mentioned
// in some notes is not required by this code.
// Each incoming connection is handled on its own thread (thread::spawn),
// so many clients can be served concurrently.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

/// Handles one client connection on its own thread.
fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 1024];

    // Read the HTTP request; if reading fails, just drop this connection.
    let n = match stream.read(&mut buffer) {
        Ok(0) => return, // client disconnected without sending anything
        Ok(n) => n,
        Err(e) => {
            eprintln!("Failed to read from client: {}", e);
            return;
        }
    };

    let request = String::from_utf8_lossy(&buffer[..n]);
    let request_line = request.lines().next().unwrap_or("");
    println!("Received request: {}", request_line);

    // Very small routing demo: "/" -> 200 OK, anything else -> 404.
    let response = if request_line.starts_with("GET / ") || request_line.starts_with("GET / HTTP") {
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\nHello, world!"
    } else {
        "HTTP/1.1 404 NOT FOUND\r\nContent-Type: text/plain\r\n\r\n404 Not Found"
    };

    if let Err(e) = stream.write_all(response.as_bytes()) {
        eprintln!("Failed to write response: {}", e);
        return;
    }
    let _ = stream.flush();
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").expect("Failed to bind to 127.0.0.1:8080");
    println!("Server listening on port 8080... (stop with Ctrl+C)");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                // One thread per connection -> multithreaded server
                thread::spawn(move || {
                    handle_client(stream);
                });
            }
            Err(e) => eprintln!("Failed to accept connection: {}", e),
        }
    }
}
