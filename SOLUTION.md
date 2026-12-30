# Solution — crackme-rs

> **Spoiler alert**: this file walks through the full solution. Try the binary first.

## 1. Observe the behaviour

```bash
./crackme-rs
# Enter the license key (XXXX-XXXX-XXXX-XXXX):
# > AAAA-AAAA-AAAA-AAAA
# [+] stage 1: group 1 decoded (0)
# ...
# [-] stage 2: group 2 checksum FAILED
# ACCESS DENIED
```

So the key has the shape `XXXX-XXXX-XXXX-XXXX`, each group is decoded as a
base-36 number using the alphabet `A-Z0-9`, and every group is then checked
individually (stage 2) before one final "mix" check (stage 3).

`./crackme-rs --hint` prints the same hints.

## 2. Look at the constants

```bash
strings ./crackme-rs | head
objdump -d ./crackme-rs | less       # or load it in Ghidra / radare2
```

In `main` you can find:

- `MUL = 31`, `ADD = 17`, `MOD = 0x19A100` (1 679 616 = 36⁴)
- an array of four 32-bit constants (`TARGET_OBF`)
- `KEY_MASK = 0x5A5A5A5A` used with `xor`
- `GLOBAL_OBF = 0x1357566E`, `GLOBAL_MASK = 0x13579BDF`, `GLOBAL_MOD = 65521`

## 3. Reconstruct the equations

For each group *i* the check is:

```
(g_i * 31 + 17) mod 36^4  ==  TARGET_OBF[i] ^ 0x5A5A5A5A
```

with

```
TARGET_OBF = [1515011978, 1516219376, 1516053622, 1514745455]
```

After un-XORing:

```
TARGET = [1533392, 389546, 491052, 1274933]
```

Because `gcd(31, 36⁴) = 1`, the multiplier is invertible:

```
g_i = (TARGET[i] - 17) * 31⁻¹  mod 36⁴
```

The final stage checks:

```
((g0 ^ g1) + (g2 ^ g3)) mod 65521 == 0x1357566E ^ 0x13579BDF = 52657
```

## 4. Solve it

`solution/solve.py` does exactly that:

```bash
$ python3 solution/solve.py
[+] recovered key: KMWJ-Z3P1-BSBB-8UEM
[+] global check : 52657 expected: 52657
[+] key verified — paste it into crackme-rs
```

Verify:

```bash
$ ./crackme-rs KMWJ-Z3P1-BSBB-8UEM
[+] stage 1: group 1 decoded (...)
...
[+] stage 3: final mix OK

  █████╗  ██████╗ ██████╗███████╗███████╗███████╗
  ...
        G R A N T E D  —  well played, hacker
```

## Alternative: brute force

Each group is independent and there are only 36⁴ = 1 679 616 possibilities.
A 10-line brute force over one group (checking `(g * 31 + 17) % MOD`) finds
the same value in a few milliseconds in C or Rust — and the per-group check
in the binary makes it easy to verify one group at a time.

## Lessons

- Simple XOR obfuscation of constants does not protect them — static analysis
  recovers them in seconds.
- Modular arithmetic with a non-invertible step would have made the check
  unsatisfiable; the solver must notice `gcd(31, 36⁴) = 1`.
- The "global mix" check adds no real security: once the four groups are
  known, it is just a verification step.
