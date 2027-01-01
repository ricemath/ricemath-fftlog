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
