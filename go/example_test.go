package fftlog_test

import (
	"errors"
	"fmt"

	fftlog "github.com/ricemath/ricemath-fftlog/go"
)

func ExampleLnGamma() {
	// docs:start
	z := fftlog.NewComplex(0.25, 0.125)
	r, err := fftlog.LnGamma(z)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("ln gamma = %.10g %+.10gi\n", r.Re, r.Im)
	// docs:end
	// Output:
	// PLACEHOLDER
}

func ExampleMellinScratchLen() {
	length, ok := fftlog.MellinScratchLen(8)
	fmt.Printf("length = %d, ok = %t\n", length, ok)
	// Output:
	// PLACEHOLDER
}

func Example_errors() {
	// docs:start
	_, err := fftlog.LnGamma(fftlog.NewComplex(-1.0, 0.0))
	var bad *fftlog.InvalidInputError
	fmt.Println("is invalid input:", errors.Is(err, fftlog.ErrInvalidInput))
	if errors.As(err, &bad) {
		fmt.Printf("name = %s, reason = %s\n", bad.Name, bad.Reason)
	}
	// docs:end
	// Output:
	// PLACEHOLDER
}
