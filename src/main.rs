//! crackme-rs — find the license key.
//!
//! The key is 4 groups of 4 characters from A-Z0-9, separated by dashes:
//!     XXXX-XXXX-XXXX-XXXX
//!
//! Validation runs in three stages:
//!   1. Format + base-36 decoding of every group
//!   2. Per-group transform: (g * 31 + 17) mod 36^4 == TARGET[i]   (obfuscated)
//!   3. Global mix: (g0 ^ g1) + (g2 ^ g3) mod 65521 == CHECK       (obfuscated)
//!
//! This is a learning challenge: solve it by static analysis, not by guessing.

use std::env;
use std::io::{self, Write};
use std::process::exit;

const ALPHABET: &[u8; 36] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
const MOD: u32 = 1_679_616; // 36^4
const MUL: u32 = 31;
const ADD: u32 = 17;

/// TARGET[i] ^ KEY_MASK
const TARGET_OBF: [u32; 4] = [1515011978, 1516219376, 1516053622, 1514745455];
const KEY_MASK: u32 = 0x5A5A_5A5A;

/// CHECK ^ GLOBAL_MASK
const GLOBAL_OBF: u32 = 0x1357_566e;
const GLOBAL_MASK: u32 = 0x1357_9BDF;
const GLOBAL_MOD: u32 = 65521;

const HINT: &str = "\
Hint:
  * The key looks like XXXX-XXXX-XXXX-XXXX, characters from A-Z0-9.
  * Each group is a base-36 number (A=0, B=1, ... Z=25, 0=26, ... 9=35).
  * Every group is checked against an obfuscated constant.
    The constants in the binary are XORed with a fixed mask — look for it.
  * The per-group transform is reversible: find the multiplier and the
    additive constant in the disassembly, then invert the modular multiply.
  * A Python solver is in solution/solve.py (no peeking until you try!).";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.iter().any(|a| a == "--hint" || a == "-h") {
        println!("{HINT}");
        return;
    }

    println!("╔══════════════════════════════════════╗");
    println!("║            crackme-rs 0.1.0          ║");
    println!("╚══════════════════════════════════════╝");
    println!("Enter the license key (XXXX-XXXX-XXXX-XXXX):");

    let key = if let Some(k) = args.first() {
        k.trim().to_string()
    } else {
        let mut buf = String::new();
        print!("> ");
        let _ = io::stdout().flush();
        if io::stdin().read_line(&mut buf).is_err() {
            eprintln!("[!] failed to read the key");
            exit(2);
        }
        buf.trim().to_string()
    };

    let parts: Vec<&str> = key.split('-').collect();
    if parts.len() != 4 {
        println!("[-] stage 1: expected 4 groups separated by '-'");
        println!("ACCESS DENIED");
        exit(1);
    }

    let mut groups = [0u32; 4];
    for (i, part) in parts.iter().enumerate() {
        match decode_group(part) {
            Some(v) => {
                groups[i] = v;
                println!("[+] stage 1: group {} decoded ({v})", i + 1);
            }
            None => {
                println!("[-] stage 1: group {} is not 4 valid A-Z0-9 characters", i + 1);
                println!("ACCESS DENIED");
                exit(1);
            }
        }
    }

    let mut all_ok = true;
    for i in 0..4 {
        let expected = TARGET_OBF[i] ^ KEY_MASK;
        let got = groups[i].wrapping_mul(MUL).wrapping_add(ADD) % MOD;
        if got == expected {
            println!("[+] stage 2: group {} checksum OK", i + 1);
        } else {
            println!("[-] stage 2: group {} checksum FAILED", i + 1);
            all_ok = false;
        }
    }
    if !all_ok {
        println!("ACCESS DENIED");
        exit(1);
    }

    let global = ((groups[0] ^ groups[1]).wrapping_add(groups[2] ^ groups[3])) % GLOBAL_MOD;
    if global != (GLOBAL_OBF ^ GLOBAL_MASK) {
        println!("[-] stage 3: final mix FAILED");
        println!("ACCESS DENIED");
        exit(1);
    }
    println!("[+] stage 3: final mix OK");

    println!();
    println!("  █████╗  ██████╗ ██████╗███████╗███████╗███████╗");
    println!(" ██╔══██╗██╔════╝██╔════╝██╔════╝██╔════╝██╔════╝");
    println!(" ███████║██║     ██║     █████╗  ███████╗███████╗");
    println!(" ██╔══██║██║     ██║     ██╔══╝  ╚════██║╚════██║");
    println!(" ██║  ██║╚██████╗╚██████╗███████╗███████║███████║");
    println!(" ╚═╝  ╚═╝ ╚═════╝ ╚═════╝╚══════╝╚══════╝╚══════╝");
    println!("        G R A N T E D  —  well played, hacker");
}

fn decode_group(s: &str) -> Option<u32> {
    if s.len() != 4 {
        return None;
    }
    let mut value = 0u32;
    for &b in s.as_bytes() {
        let digit = ALPHABET.iter().position(|&c| c == b)? as u32;
        value = value * 36 + digit;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_base36_groups() {
        assert_eq!(decode_group("AAAA"), Some(0));
        assert_eq!(decode_group("AAAB"), Some(1));
        assert_eq!(decode_group("AABA"), Some(36));
        assert_eq!(decode_group("ZZZZ"), Some(25 * (36 * 36 * 36 + 36 * 36 + 36 + 1)));
        assert_eq!(decode_group("9999"), Some(36 * 36 * 36 * 36 - 1));
    }

    #[test]
    fn rejects_bad_groups() {
        assert!(decode_group("abc").is_none());
        assert!(decode_group("AAAAA").is_none());
        assert!(decode_group("ab!!").is_none());
    }

    #[test]
    fn known_key_passes_all_stages() {
        let key = "KMWJ-Z3P1-BSBB-8UEM";
        let parts: Vec<&str> = key.split('-').collect();
        let mut g = [0u32; 4];
        for (i, p) in parts.iter().enumerate() {
            g[i] = decode_group(p).unwrap();
        }
        for i in 0..4 {
            let expected = TARGET_OBF[i] ^ KEY_MASK;
            assert_eq!(g[i].wrapping_mul(MUL).wrapping_add(ADD) % MOD, expected);
        }
        let global = ((g[0] ^ g[1]).wrapping_add(g[2] ^ g[3])) % GLOBAL_MOD;
        assert_eq!(global, GLOBAL_OBF ^ GLOBAL_MASK);
    }
}
