use flate2::read::ZlibDecoder;
#[allow(unused_imports)]
use std::env;
#[allow(unused_imports)]
use std::fs;
use std::io;
use std::io::prelude::*;

fn decode_reader(bytes: Vec<u8>) -> io::Result<String> {
    let mut z = ZlibDecoder::new(&bytes[..]);
    let mut s = Vec::new();
    z.read_to_end(&mut s)?;
    // Git object = "<type> <size>\0<content>"
    let null_pos = s.iter().position(|&b| b == 0).unwrap();
    let content = &s[null_pos + 1..];
    Ok(String::from_utf8_lossy(content).to_string())
}


fn init() {
    fs::create_dir(".git").unwrap();
    fs::create_dir(".git/objects").unwrap();
    fs::create_dir(".git/refs").unwrap();
    fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
    println!("Initialized git repository")
}
fn main() {
    eprintln!("Logs");
    let args: Vec<String> = env::args().collect();
    match args[1].as_str() {
        "init" => init(),
        "cat-file" => {
            if args[2] == "-p" {
                let object_hash = args[3].clone();

                let path = format!(".git/objects/{}/{}", &object_hash[..2], &object_hash[2..]);
                let f = fs::read(path).unwrap();

                let decoded = decode_reader(f).unwrap();
                print!("{}", decoded);
            } else {
                println!("wrong args")
            }
        }
        arg => {
            println!("rgit: {} is not a git command", arg);
        }
    }
}
