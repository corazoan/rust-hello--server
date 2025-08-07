use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        handle_connection(stream);
    }
}

fn handle_connection(mut strm: TcpStream) {
    let buf_reader = BufReader::new(&strm);

    let status_line = "HTTP/1.1 200 OK";
    let content = fs::read_to_string("index.html").unwrap();

    let length = content.len();
    let response = format!("{status_line}\r\nContent-Length:{length}\r\n\r\n{content}");
    strm.write_all(response.as_bytes()).unwrap()
}
