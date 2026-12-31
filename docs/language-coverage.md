# Language coverage

`tools/check_language_functions.py` compares each language folder with the functions of the C header.
The table lists each function that a language does not have under its own name, and why. If a function is there under another name, the reason says "the name is X".
A reason must be a fact. An entry for a function that is there fails the check.
The `_f32` form is the same function in single precision.

| language | function | reason |
|---|---|---|
| wasm | `from_f64` | A JavaScript number is a double, so the conversion is the identity. |
| wasm | `to_f64` | A JavaScript number is a double, so the conversion is the identity. |
| wasm | `atan2` | JavaScript has Math.atan2 built in; the wrapper adds no copy. |
| wasm | `hypot` | JavaScript has Math.hypot built in; the wrapper adds no copy. |
| perl | `from_f64` | A Perl number is a double, so the conversion is the identity. |
| perl | `to_f64` | A Perl number is a double, so the conversion is the identity. |
| perl | `is_finite` | Perl has no single call here; a user tests a number with the core operators. |
| perl | `atan2` | Perl has atan2 built in; the dist adds no copy. |
| perl | `hypot` | POSIX::hypot is in the Perl core; the dist adds no copy. |
| ada | `hankel_ogata_nodes` | The generic procedure Hankel_Ogata takes the function as a generic parameter and computes the nodes inside. |
| excel | `from_f64` | A worksheet number is a double, so the conversion is the identity. |
| excel | `to_f64` | A worksheet number is a double, so the conversion is the identity. |
| excel | `atan2` | The worksheet has ATAN2 built in; the add-in adds no copy. |
| excel | `hypot` | The worksheet has SQRT and SUMSQ built in; the add-in adds no copy. |
| excel | `hankel_ogata_nodes` | The Ogata functions have no Excel form (a callback cannot be a cell); see docs/excel.md. |
| excel | `hankel_ogata` | The function takes a callback and has no Excel form; see docs/excel.md. |
| excel-xll | `from_f64` | A worksheet number is a double, so the conversion is the identity. |
| excel-xll | `to_f64` | A worksheet number is a double, so the conversion is the identity. |
| excel-xll | `is_finite` | A worksheet cell holds no infinity or NaN; Excel gives an error value instead. |
| excel-xll | `atan2` | The worksheet has ATAN2 built in; the XLL adds no copy. |
| excel-xll | `hypot` | The worksheet has SQRT and SUMSQ built in; the XLL adds no copy. |
| excel-xll | `hankel_ogata_nodes` | The Ogata functions have no XLL form (a callback cannot be a cell); see docs/excel-xll.md. |
| excel-xll | `hankel_ogata` | The function takes a callback and has no XLL form; see docs/excel-xll.md. |
| wasm | `ln` | JavaScript has Math.log built in; the wrapper adds no copy. |
| perl | `ln` | Perl has log built in; the dist adds no copy. |
| excel | `ln` | The worksheet has LN built in; the add-in adds no copy. |
| excel-xll | `ln` | The worksheet has LN built in; the XLL adds no copy. |
| excel | `is_finite` | A worksheet cell holds no infinity or NaN; Excel gives an error value instead. |
| excel-xll | `new` | The C function builds a complex struct; a worksheet passes the real and imaginary parts as two numbers, so the XLL has no call for it. |
| ada | `mellin_scratch_len` | The name is Scratch_Len in the package Ricemath_Fftlog.Mellin. |
| wasm | `ln_gamma_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| wasm | `low_ringing_offset_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| wasm | `reciprocal_center_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| go | `ln_gamma_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| go | `low_ringing_offset_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| go | `reciprocal_center_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| ada | `ln_gamma_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| ada | `low_ringing_offset_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| ada | `reciprocal_center_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| r | `ln_gamma_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| r | `low_ringing_offset_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| r | `reciprocal_center_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| java | `ln_gamma_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| java | `low_ringing_offset_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| java | `reciprocal_center_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| csharp | `ln_gamma_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| csharp | `low_ringing_offset_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| csharp | `reciprocal_center_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| fortran | `ln_gamma_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| fortran | `low_ringing_offset_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| fortran | `reciprocal_center_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| cobol | `ln_gamma_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| cobol | `low_ringing_offset_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| cobol | `reciprocal_center_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| perl | `ln_gamma_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| perl | `low_ringing_offset_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| perl | `reciprocal_center_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| matlab | `ln_gamma_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| matlab | `low_ringing_offset_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| matlab | `reciprocal_center_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| excel | `ln_gamma_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| excel | `low_ringing_offset_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| excel | `reciprocal_center_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| excel-xll | `ln_gamma_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| excel-xll | `low_ringing_offset_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| excel-xll | `reciprocal_center_batch` | Table batch calls with caller-owned result buffers are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms. |
| wasm | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| wasm | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| python | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| python | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| go | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| go | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| ada | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| ada | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| r | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| r | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| java | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| java | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| csharp | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| csharp | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| fortran | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| fortran | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| cobol | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| cobol | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| perl | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| perl | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| matlab | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| matlab | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| excel | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| excel | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| excel-xll | `*_ratio` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
| excel-xll | `*_i64` | The C library alone has the form; this folder binds the plain and `_f32` functions, and its numbers are `f64`. |
