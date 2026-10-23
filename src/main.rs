use std::io::{self, Write};
use chrono::{Local, Timelike};
use rpassword::prompt_password;
use argon2::{
    password_hash::{
        rand_core::OsRng,
        PasswordHash, PasswordHasher, SaltString,
    },
    Argon2,
};
use chacha20poly1305::{XChaCha20Poly1305, Key, XNonce};
use chacha20poly1305::aead::{Aead, KeyInit, Generate};
use std::net::IpAddr;

fn main() {
    let mut username_in = String::new();
    let mut hostname_in = String::new();
    println!("\u{001B}[31m[ ERASURE ]\u{001B}[0m\nthe \u{001B}[95mprivacy\u{001B}[0m focused CLI chat");
    print!("\nplease enter a username: \u{001B}[96m");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut username_in)
        .expect("\u{001B}[31m[ ERASURE ] failed to read line\u{001B}[0m");
    let mut username = username_in.trim();
    let usernamelet = username_in.trim();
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
    let mut root = 0;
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
            if root == 1 {
                username = usernamelet;
                root = 0;
            }
            else {
                break;
            }
        } else if cmd == "su" {
            username = "root";
            root = 1;
        } else if cmd == "clear" {
            print!("\x1B[2J\x1B[1;1H");
            io::stdout().flush();
        } else if cmd == "connect" {
        	let mut ip = String::new();
        	loop {
            	let mut ip_in = String::new();
            	print!("please enter the target ip: \u{001B}[95m");
            	io::stdout().flush().unwrap();
            	io::stdin()
            	    .read_line(&mut ip_in)
            	    .expect("\u{001B}[31m[ ERASURE ] failed to read line\u{001B}[0m");
            	ip = ip_in.trim().to_string();
            	if ip.parse::<IpAddr>().is_ok() {
            		break
            	} else {
            		eprintln!("\u{001B}[31m[ ERASURE ] please enter a valid IP address.\u{001B}[0m")
            	}
            }
            println!("\u{001B}[0mconnecting to \u{001B}[95m{}\u{001B}[0m...", ip);
            eprintln!("\u{001B}[31m[ ERASURE ] connections are not yet supported.\n\u{001B}[0m");
            let passphrase = prompt_password("please enter the \u{001B}[32mpassphrase\u{001B}[0m for this chat: ").unwrap();
            let salt = SaltString::generate(&mut OsRng);
            let hash = Argon2::default()
                .hash_password(passphrase.as_bytes(), &salt)
                .expect("\u{001B}[31m[ ERASURE ] failed to hash passphrase\u{001B}[0m")
                .serialize()
                .to_string();
            let passphrase = String::new();
            println!("successfully hashed \u{001B}[32mpassphrase\u{001B}[0m");
            let key_bytes = &hash.as_bytes()[0..32];
            let key = Key::from_slice(key_bytes);
            let cipher = XChaCha20Poly1305::new(key);
            let nonce = XNonce::generate();
            eprintln!("\u{001B}[31m[ ERASURE ] pgp is not yet supported.\n[ ERASURE ] using mock pgp for PoC\n\u{001B}[0m");
            let pgp = b"this is an example key";
            let epgp = cipher.encrypt(&nonce, pgp.as_ref())
                .expect("\u{001B}[31m[ ERASURE ] failed to encrypt pgp\u{001B}[0m");
            println!("successfully encrypted pgp key");
        }
    }
}
