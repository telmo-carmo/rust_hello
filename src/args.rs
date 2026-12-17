use clap::Parser;
use std::env;

#[derive(Parser)]
#[command(version, about = "A simple greeting program")]
struct Args {
    /// Name to greet
    #[arg(short, long)]
    name: String,

    /// Number of greetings
    #[arg(short, long, default_value_t = 1)]
    count: u32,

    /// Optional flag to enable verbose output
    #[arg(short, long)]
    verbose: bool,
}

fn main() {
    let cargs: Vec<String> = env::args().collect();
    println!("Arguments: {:?}", cargs);

    let args = Args::parse();

    if args.verbose {
        println!("count {} name {}", args.count, args.name);
    } else {
        println!("name {}", args.name);
    }
}
