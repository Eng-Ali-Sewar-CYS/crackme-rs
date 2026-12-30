#!/usr/bin/env python3
"""
Solver for crackme-rs.

Recovers the license key without brute force:
  1. The binary XORs each TARGET_OBF[i] with KEY_MASK (0x5A5A5A5A).
  2. Each group satisfies: (g * 31 + 17) mod 36^4 == TARGET[i]
     Since gcd(31, 36^4) == 1, invert 31 mod 36^4.
  3. The global check is verified at the end.

Usage:
    python3 solution/solve.py
"""

ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"
MOD = 36 ** 4

MUL = 31
ADD = 17

TARGET_OBF = [1515011978, 1516219376, 1516053622, 1514745455]
KEY_MASK = 0x5A5A5A5A

GLOBAL_OBF = 0x1357566E
GLOBAL_MASK = 0x13579BDF
GLOBAL_MOD = 65521


def to_base36(n: int, width: int = 4) -> str:
    out = ""
    for _ in range(width):
        out = ALPHABET[n % 36] + out
        n //= 36
    return out


def main() -> None:
    targets = [t ^ KEY_MASK for t in TARGET_OBF]
    inv = pow(MUL, -1, MOD)

    groups = [((t - ADD) * inv) % MOD for t in targets]
    key = "-".join(to_base36(g) for g in groups)

    # verify the global mix the same way the binary does
    global_check = ((groups[0] ^ groups[1]) + (groups[2] ^ groups[3])) % GLOBAL_MOD
    expected_global = GLOBAL_OBF ^ GLOBAL_MASK

    print("[+] recovered key:", key)
    print("[+] global check :", global_check, "expected:", expected_global)
    if global_check != expected_global:
        print("[!] global mix mismatch (constants changed?)")
        raise SystemExit(1)
    print("[+] key verified — paste it into crackme-rs")


if __name__ == "__main__":
    main()
