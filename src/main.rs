use clap::Parser;
use std::fs;
use std::{
    path::{PathBuf, absolute},
    process,
};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    file_path: PathBuf,
}

fn main() {
    let args = Args::parse();

    if !args.file_path.exists() {
        let abs_path = absolute(&args.file_path)
            .expect("Couldn't generate an absolute path from the file path");
        eprintln!("The file that you passed doesn't exist: {:#?}", abs_path);
        std::process::exit(1);
    }

    println!("File path that was passed {:#?}", args.file_path);
}
