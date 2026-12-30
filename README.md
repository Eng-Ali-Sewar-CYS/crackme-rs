# crackme-rs

[![CI](https://github.com/Eng-Ali-Sewar-CYS/crackme-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/Eng-Ali-Sewar-CYS/crackme-rs/actions)
![Rust](https://img.shields.io/badge/rust-stable-orange)
![License](https://img.shields.io/badge/license-MIT-blue)
![Level](https://img.shields.io/badge/difficulty-beginner%20→%20intermediate-yellow)

A small **reverse-engineering challenge** written in Rust. The binary asks for a license key in the form `XXXX-XXXX-XXXX-XXXX` and validates it in three stages. Your job: recover a valid key.

```
$ ./crackme-rs
╔══════════════════════════════════════╗
║            crackme-rs 0.1.0          ║
╚══════════════════════════════════════╝
Enter the license key (XXXX-XXXX-XXXX-XXXX):
> AAAA-AAAA-AAAA-AAAA
[+] stage 1: group 1 decoded (0)
...
[-] stage 2: group 2 checksum FAILED
ACCESS DENIED
```

## What's inside

| Stage | What it checks |
|---|---|
| 1 | Format `XXXX-XXXX-XXXX-XXXX` and base-36 decoding with the alphabet `A-Z0-9` |
| 2 | Per group: `(g * 31 + 17) mod 36^4 == TARGET[i]` — the four targets are XOR-obfuscated in the binary |
| 3 | Final mix: `((g0 ^ g1) + (g2 ^ g3)) mod 65521 == CHECK` — also XOR-obfuscated |

Passing all three prints the ASCII `ACCESS GRANTED` banner.

## Rules of the game

- **No brute force needed** — but it's allowed (36⁴ per group is small).
- Preferred path: static analysis with `objdump`, `strings`, Ghidra, radare2 or `gdb`.
- `--hint` prints a few pointers if you get stuck.

## Build & run

```bash
git clone https://github.com/Eng-Ali-Sewar-CYS/crackme-rs.git
cd crackme-rs
cargo build --release

./target/release/crackme-rs            # interactive
./target/release/crackme-rs --hint     # hints
./target/release/crackme-rs KEY        # try a key directly
```

## Spoiler

The full walkthrough is in [`SOLUTION.md`](SOLUTION.md) and the solver script is
[`solution/solve.py`](solution/solve.py). Try it yourself first.

## Why this repo exists

A compact practice target for people learning reverse engineering with Rust
binaries: XOR-obfuscated constants, a modular inverse, and a check that is
easy to verify but requires you to read the assembly.

## Tests

Use the current stable Rust toolchain and Python 3 (the smoke tests use local fixtures only).

```bash
cargo test --locked
cargo build --locked --release
python3 tests/smoke.py target/release/crackme-rs
```

3 unit tests: base-36 decoding, invalid input rejection, and the known key
passing all three stages.

## License

MIT
