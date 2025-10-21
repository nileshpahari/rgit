use flate2::read::ZlibDecoder;
use sha1::{Digest, Sha1};
#[allow(unused_imports)]
use std::env;
#[allow(unused_imports)]
use std::fs;
use std::fs::create_dir_all;
use std::fs::File;
use std::io;
use std::io::prelude::*;

use flate2::write::ZlibEncoder;
use flate2::Compression;

use io::Result;

fn decode_reader<T: Read>(f: T) -> Result<String> {
    let mut z = ZlibDecoder::new(f);
    let mut buffer = vec![];
    z.read_to_end(&mut buffer).unwrap();
    // Git object = "<type> <size>\0<content>"
    let null_pos = buffer.iter().position(|&b| b == 0).unwrap();
    let content = &buffer[null_pos + 1..];
    Ok(String::from_utf8_lossy(content).to_string())
}

fn cmd_init() {
    fs::create_dir(".git").unwrap();
    fs::create_dir(".git/objects").unwrap();
    fs::create_dir(".git/refs").unwrap();
    fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
    println!("Initialized git repository")
}

fn cmd_cat_file(args: &Vec<String>) {
    if args[2] == "-p" {
        let object_hash = args[3].clone();
        let path = format!(".git/objects/{}/{}", &object_hash[..2], &object_hash[2..]);
        // let f = fs::read(path).unwrap();
        let f = fs::File::open(path).unwrap();
        let decoded = decode_reader(f).unwrap();
        print!("{}", decoded);
    } else {
        println!("wrong args")
    }
}

fn cmd_hash_object(args: &Vec<String>) {
    // first approach
    // let path = args[2].clone();
    // let mut f = fs::File::open(path).unwrap();
    // // let buffer = vec![];
    // let mut s = String::new();
    // f.read_to_string(&mut s).unwrap();
    // s = format!("blob {}\0{}", s.len(), s);
    // let mut hasher = Sha1::new();
    // hasher.update(&s);
    // let result = hasher.finalize();
    // // dbg!("{}", result);
    // let hex = hex::encode(result);
    // // let x = str::from_utf8(&result).unwrap();
    // print!("{}", hex);
    // if args[2] == "-w" {
    // } else {
    // }
    // second approach
    let path: String;
    let to_write: bool;
    if args[2] == "-w" {
        path = args[3].clone();
        to_write = true;
    } else {
        path = args[2].clone();
        to_write = false;
    }
    let bytes = fs::read(path).unwrap();
    let header = format!("blob {}\0", bytes.len());
    let mut contents = header.into_bytes();
    contents.extend(bytes);

    let mut hasher = Sha1::new();
    hasher.update(&contents);
    let result = hasher.finalize();
    let hex = hex::encode(result);
    if to_write {
        let path = format!(".git/objects/{}/{}", &hex[..2], &hex[2..]);
        let w = vec![];
        let mut e = ZlibEncoder::new(w, Compression::default());
        e.write_all(contents.as_ref()).unwrap();
        let compressed_bytes = e.finish().unwrap();
        // creates dir if needed
        create_dir_all(format!(".git/objects/{}", &hex[..2])).unwrap();
        let mut buffer = File::create(path).unwrap();
        buffer.write_all(&compressed_bytes).unwrap();
    }
    println!("{}", hex);
}

fn main() {
    eprintln!("Logs");
    let args: Vec<String> = env::args().collect();
    match args[1].as_str() {
        "init" => cmd_init(),
        "hash-object" => {
            cmd_hash_object(&args);
        }
        "cat-file" => {
            cmd_cat_file(&args);
        }
        arg => {
            println!("collision: {} is not a git command", arg);
        }
    }
}

// later stuff
// #[derive(Debug)]
// pub struct GitRepository {
//     pub worktree: PathBuf,
//     pub gitdir: PathBuf,
//     pub conf: Option<Ini>,
// }
//
// #[derive(Debug, thisError::Error)]
// pub enum GitError {
//     #[error("Not a Git repository: {0}")]
//     NotARepo(String),
//     #[error("Configuration file missing")]
//     MissingConfig,
//     #[error("Unsupported repository format version: {0}")]
//     BadVersion(i32),
//     #[error(transparent)]
//     Io(#[from] io::Error),
//     #[error(transparent)]
//     Ini(#[from] ini::Error),
// }
// impl GitRepository {
//     fn new<P: AsRef<Path>>(path: P, force: bool) -> Result<Self, GitError> {
//         let worktree = path.as_ref().to_path_buf();
//         let gitdir = worktree.join(".git");
//         if !force && !gitdir.is_dir() {
//             return Err(GitError::NotARepo(worktree.display().to_string()));
//         }
//
//         Ok(Self {
//             worktree,
//             gitdir,
//             conf,
//         })
//     }
// }
