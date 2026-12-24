// Package fftlog is a pure Go port of the Rust crate ricemath-fftlog of this
// repository. It uses the units of src/lib.rs and the Go standard library only.
package fftlog

// Version is the version of the port. It equals the crate version.
const Version = "0.1.0"

// Float is the set of float types that the functions accept, as the Rust Float trait.
type Float interface{ ~float32 | ~float64 }
