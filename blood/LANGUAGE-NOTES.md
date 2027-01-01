# Blood language limits

## Complex arithmetic uses methods

Blood 0.0.25 has no arithmetic operator overloads.
The port uses `add`, `sub` and `mul` for the Rust operator methods.
The order and precision of the operations stay the same.
This is a language limit, not a compiler fault.

This small program shows the method form. It returns zero.

```blood
namespace demo
struct Pair { re: f64, im: f64 }
fn Pair.add(a: Pair, b: Pair) -> Pair {
    Pair { re: a.re + b.re, im: a.im + b.im }
}
fn main() -> u8 {
    let a = Pair { re: 2.0, im: 3.0 }
    let b = Pair { re: 4.0, im: 5.0 }
    let sum = a.add(b)
    if sum.re == 6.0 && sum.im == 8.0 { 0 } else { 1 }
}
```

Use this manifest:

```blood
Package { name: "demo", entry: "demo.main", caps: [] }
```

In a fresh folder, run these commands:

```sh
ulimit -v 8388608
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
nice -n 10 blood build demo.main -o ./demo
./demo
```

The complex types use separate concrete f64 and f32 implementations.
Blood does not permit arithmetic on an unconstrained generic type.
The zero constants are `Complex_ZERO` and `Complex_f32_ZERO`.
`Error.message()` gives the Rust display text.
The derived `Show` form gives the variant and its fields.

## Program entry result

Program entries return `()` or `u8`.
The demonstration above uses `u8`; the check member does the same.
An `i32` result passes the initial check but is refused when the program is built.
The build reports `program entry must return () or u8 (entry)`.

## Generic arithmetic

This small standalone case shows the language limit:

```blood
namespace generic_demo
fn twice<T>(x: T) -> T { x + x }
```

Use this manifest:

```blood
Package { name: "generic_demo", caps: [] }
```

With the same memory limit and offline environment shown above,
`nice -n 10 blood check` rejects `x + x` with `invalid_operator`.
The port uses concrete float functions instead.
No refused source is part of the workspace.

## Native reference replay

`bash blood/gate.sh` writes `target/blood/table.tsv` from the Rust library.
It copies the workspace to `target/blood/work` without a compiler store.
The check program reads that table as its sole argument.
Each row has a function name, its inputs, and its result, separated by tabs.
A complex number is a comma-separated pair of fixed-width hexadecimal bits.
Error rows use the variant name and its fields, followed by its display text.
The reader compares native results and consumes a set of required input identities.
No expected numeric result is stored in either implementation.
An unknown, missing, duplicate or changed case fails the replay.
The Node acceptance script also checks the table format and damaged tables.
This project uses native tests and Node checks, with no pytest files.

Batch is deferred under the module order rule.
It needs `gamma.ln_gamma`, `coefficient.low_ringing_offset`, and
`grid.reciprocal_center` and their later elementary math ports.
No batch source or private copy of these functions is added here.

## NaN sign in a constant division

The locked Rust source returns `0.0 / 0.0` for negative y0 and y1 inputs.
The Rust reference has bits `7ff8000000000000`.
Blood 0.0.25 evaluates the expression with bits `fff8000000000000`.
IEEE arithmetic does not fix this NaN sign. This is not a compiler fault.
The port omits y0 and y1 to keep the source operations and exact-bit rule.
Both module heads give the first input and both results.
A possible language enhancement is a documented constant NaN bit policy.

This complete case checks the Blood bits and returns zero:

```blood
namespace nan_sign
pub fn main() -> u8 {
    let x: f64 = 0.0 / 0.0
    if x.to_bits() == 0xfff8000000000000 { 0 } else { 1 }
}
```

Use this `package.blood`:

```blood
Package { name: "nan_sign", entry: "nan_sign.main", caps: [] }
```

Run in the same folder:

```sh
ulimit -v 8388608
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
nice -n 10 blood build nan_sign.main -o ./nan-sign
./nan-sign
```

The result is exit status zero. Using `0x7ff8000000000000` gives exit status one.

## Integer complement and wrapping

Blood 0.0.25 uses `!` for Boolean negation.
The integer expression `!x` is refused with `invalid_operator: found u32`.
Use XOR with the all-one word for the integer complement.
The jn port keeps the source wrapping addition in a private helper.
A possible language enhancement is an integer complement operator.

This complete case returns zero:

```blood
namespace complement
@overflow(wrap)
priv fn low_nonzero(x: u32) -> u32 { (x | ((x ^ 0xffffffff) + 1)) >> 31 }
pub fn main() -> u8 {
    if low_nonzero(0) == 0 && low_nonzero(1) == 1 && low_nonzero(0xffffffff) == 1 {
        0
    } else { 1 }
}
```

Use this `package.blood`:

```blood
Package { name: "complement", entry: "complement.main", caps: [] }
```

Run in the same folder:

```sh
ulimit -v 8388608
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
nice -n 10 blood build complement.main -o ./complement
./complement
```

The result is exit status zero.
Replacing `(x ^ 0xffffffff)` with `!x` gives the rejection above.
This is a language limit. No compiler fault was found in the remaining ports.
