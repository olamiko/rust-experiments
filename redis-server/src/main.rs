use clap::{Parser, Subcommand};
use std::{
    io::{self, BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
};

#[derive(Parser)]
#[command(version, about, propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Connect { ip_and_port: String },
}
#[repr(u8)]
#[derive(Debug)]
enum RedisSpec {
    SIMPLE_STRINGS = u8::from_le_bytes(*b"+"),
    BULK_STRINGS = u8::from_le_bytes(*b"$"),
    ARRAYS = u8::from_le_bytes(*b"*"),
}

impl From<RedisSpec> for u8 {
    fn from(value: RedisSpec) -> Self {
        value as u8
    }
}

fn handle_connection(tcp_stream: &mut TcpStream) -> io::Result<()> {
    let LF_byte = u8::from_le_bytes(*b"\n");
    let mut buf_reader = BufReader::new(tcp_stream.by_ref());

    // Commands are always an array of bulk strings
    // *2\r\n$5\r\nhello\r\n$5\r\nworld\r\n
    let mut buffer = Vec::new();
    buf_reader.read_until(LF_byte, &mut buffer)?;

    let number_of_elements: usize = String::from_utf8_lossy(&buffer[1..]) // Exclude the first byte since that will be a *
        .trim()
        .parse()
        .unwrap();

    let mut contents: Vec<String> = Vec::new();

    for n in 0..number_of_elements * 2 {
        let mut buffer = Vec::new();
        buf_reader.read_until(LF_byte, &mut buffer)?;
        if buffer[0] != RedisSpec::BULK_STRINGS.into() {
            let content = String::from_utf8_lossy(&buffer[0..]);
            contents.push(content.trim().to_string());
        }
    }

    // We are only building a ping-pong client so I can just check the command
    if contents[0] == "PING" && contents.len() == 2 {
        let mut to_write = String::from("$");
        to_write.push_str(contents[1].len().to_string().as_str());
        to_write.push_str("\r\n");
        to_write.push_str(contents[1].as_str());
        to_write.push_str("\r\n");

        tcp_stream.write_all(to_write.as_bytes())?;
    }else if contents.len() > 2 {
        // error
        tcp_stream.write_all(b"-ERR wrong number of arguments for 'ping' command")?;
    }
    else{
        tcp_stream.write_all(b"+PONG\r\n")?;
    }

    println!("The contents are {:?}", contents);

    Ok(())
}

fn server(ip_and_port: &String) -> io::Result<()> {
    let listener = TcpListener::bind(ip_and_port)?;

    for stream in listener.incoming() {
        handle_connection(&mut stream?)?;
    }
    Ok(())
}

// fn server(ip_and_port: &String) -> io::Result<()> {
//     let LF_byte = u8::from_le_bytes(*b"\n");
//     let stream = TcpStream::connect(ip_and_port)?;
//     println!("Successfully connected to {}", ip_and_port);

//     let mut buf_reader = BufReader::new(&stream);

//     // This is a hack to be able to use buf_reader
//     stream.try_clone()?.write_all(b"PING olaldadadda\r\n")?;
//     println!("message sent to server");

//     let mut buf = [0; 1];
//     buf_reader.read_exact(&mut buf)?;

//     let specifier = u8::from_le_bytes(buf);

//     if specifier == RedisSpec::SIMPLE_STRINGS.into() {
//         println!("Simple string detected");

//         let mut content = [0u8; 10];
//         buf_reader.read_exact(&mut content)?;
//         let response = String::from_utf8_lossy(&content);
//         println!("Received response: {}", response);
//     }
//     if specifier == RedisSpec::BULK_STRINGS.into() {
//         println!("Bulk string detected");

//         // Read the size
//         let mut content_size_buf: Vec<u8> = Vec::new();
//         buf_reader.read_until(LF_byte, &mut content_size_buf)?;
//         let response_size: usize = String::from_utf8_lossy(&content_size_buf)
//             .trim()
//             .parse()
//             .unwrap();

//         // Read the content
//         let mut content_buf = vec![0u8; response_size];
//         buf_reader.read_exact(&mut content_buf)?;
//         let response = String::from_utf8_lossy(&content_buf);
//         println!("Received response: {}", response.trim());
//     }
// Ok(())
// }

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Connect { ip_and_port } => {
            server(&ip_and_port)?;
        }
    }

    Ok(())
}
