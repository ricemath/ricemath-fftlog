// Package fftlog calculates Hankel and Mellin transforms of functions on a logarithmic
// grid with the FFTLog method. It gives the values on a partner grid, the standard
// uncertainty of each output, and the logarithm of the gamma function of a complex number.
//
// Example: ln gamma of a complex number.
//
//	z := fftlog.NewComplex(0.25, 0.125)
//	r, err := fftlog.LnGamma(z)
//	if err != nil {
//		fmt.Println("error:", err)
//		return
//	}
//	fmt.Printf("ln gamma = %.10g %+.10gi\n", r.Re, r.Im)
//
// The package is a pure Go port of the Rust crate of this repository. It uses the Go
// standard library only and works with float32 and float64. The list of the functions,
// their inputs, their errors and their methods is in go/README.md, section Functions.
// The Go name of each function is the Rust name in CamelCase; the doc comment of each
// function gives the Rust name.
package fftlog
