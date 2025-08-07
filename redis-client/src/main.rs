use clap::{Parser, Subcommand};
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::TcpStream,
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
    SIMPLE_ERROR = u8::from_le_bytes(*b"-"),
}

impl From<RedisSpec> for u8 {
    fn from(value: RedisSpec) -> Self {
        value as u8
    }
}

fn client(ip_and_port: &String) -> io::Result<()> {
    let LF_byte = u8::from_le_bytes(*b"\n");
    let stream = TcpStream::connect(ip_and_port)?;
    println!("Successfully connected to {}", ip_and_port);

    let mut buf_reader = BufReader::new(&stream);

    // This is a hack to be able to use buf_reader
    stream
        .try_clone()?
        .write_all(b"*2\r\n$4\r\nPING\r\n$11\r\nolaldadadda\r\n")?;
    // stream
    //     .try_clone()?
    //     .write_all(b"*3\r\n$4\r\nPING\r\n$11\r\nolaldadadda\r\n$11\r\nolaldadadda\r\n")?;
    println!("message sent to server");

    let mut buf = [0; 1];
    buf_reader.read_exact(&mut buf)?;

    let specifier = u8::from_le_bytes(buf);

    if specifier == RedisSpec::SIMPLE_STRINGS.into() {
        println!("Simple string detected");

        let mut content = [0u8; 10];
        buf_reader.read_exact(&mut content)?;
        let response = String::from_utf8_lossy(&content);
        println!("Received response: {}", response);
    }
    if specifier == RedisSpec::BULK_STRINGS.into() {
        println!("Bulk string detected");

        // Read the size
        let mut content_size_buf: Vec<u8> = Vec::new();
        buf_reader.read_until(LF_byte, &mut content_size_buf)?;
        let response_size: usize = String::from_utf8_lossy(&content_size_buf)
            .trim()
            .parse()
            .unwrap();

        // Read the content
        let mut content_buf = vec![0u8; response_size];
        buf_reader.read_exact(&mut content_buf)?;
        let response = String::from_utf8_lossy(&content_buf);
        println!("Received response: {}", response.trim());
    }
    if specifier == RedisSpec::SIMPLE_ERROR.into() {
        println!("Simple Error detected");

        let mut content = Vec::new();
        buf_reader.read_until(LF_byte, &mut content)?;
        let response = String::from_utf8_lossy(&content);
        println!("Received response: {}", response);
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Connect { ip_and_port } => {
            client(&ip_and_port)?;
        }
    }

    Ok(())
}
