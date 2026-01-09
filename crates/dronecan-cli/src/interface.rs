//! User interface utilities

use std::io::{self, Write};

pub fn print_header() {
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║       DroneCAN Message Parser/Analyzer Tool v0.1.0          ║");
    println!("║              High-Performance Rust Implementation            ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();
}

pub fn print_progress(current: usize, total: usize) {
    let percent = (current as f64 / total as f64 * 100.0) as usize;
    let bar_width = 50;
    let filled = (bar_width * current) / total;
    
    print!("\r[");
    for i in 0..bar_width {
        if i < filled {
            print!("=");
        } else {
            print!(" ");
        }
    }
    print!("] {}% ({}/{})", percent, current, total);
    io::stdout().flush().unwrap();
    
    if current == total {
        println!();
    }
}
