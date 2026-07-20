use std::io::{self, Write};
use chrono::{Local, Timelike};

fn main() {
    let mut username_in = String::new();
    let mut hostname_in = String::new();
    println!("\u{001B}[31m[ ERASURE ]\u{001B}[0m\nthe \u{001B}[95mprivacy\u{001B}[0m focused CLI chat");
    print!("\nplease enter a username: \u{001B}[96m");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut username_in)
        .expect("\u{001B}[31m[ ERASURE ] failed to read line\u{001B}[0m");
    let username = username_in.trim();
    print!("\u{001B}[0mplease enter a hostname: \u{001B}[95m");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut hostname_in)
        .expect("\u{001B}[31m[ ERASURE ] failed to read line\u{001B}[0m");
    let hostname = hostname_in.trim();
    let now = Local::now();
    let hour = now.hour();
    let greeting = match hour {
        5..=11 => "good morning",
        12..=16 => "good afternoon",
        17..=21 => "good evening",
        _ => "good night",
    };
    let suffix = match greeting {
        "good night" => "...",
        _ => "!"
    };
    println!("\n\u{001B}[0m{}, \u{001B}[96m{}\u{001B}[0m@\u{001B}[95m{}\u{001B}[0m{}", greeting, username, hostname, suffix);
    loop {
        let mut cmd_in = String::new();
        print!("\u{001B}[31m[ ERASURE ]\u{001B}[0m | \u{001B}[96m{}\u{001B}[0m@\u{001B}[95m{}\u{001B}[0m> ", username, hostname);
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut cmd_in)
            .expect("\u{001B}[31m[ ERASURE ] failed to read line\u{001B}[0m");
        let cmd = cmd_in.trim();
        if cmd == "exit" {
            break;
        } else if cmd == "clear" {
            print!("\x1B[2J\x1B[1;1H");
            io::stdout().flush();
        } else if cmd == "connect" {
            let mut ip_in = String::new();
            print!("please enter the target ip: \u{001B}[95m");
            io::stdout().flush().unwrap();
            io::stdin()
                .read_line(&mut ip_in)
                .expect("\u{001B}[31m[ ERASURE ] failed to read line\u{001B}[0m");
            let ip = ip_in.trim();
            println!("\u{001B}[0mconnecting to \u{001B}[95m{}\u{001B}[0m...", ip);
            println!("\u{001B}[31m[ ERASURE ] connections are not yet supported.\u{001B}[0m");
        }
    }
}