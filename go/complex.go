package fftlog

// Complex is a complex number: two floats, the real part first.
type Complex[T Float] struct {
	// Re is the real part.
	Re T
	// Im is the imaginary part.
	Im T
}

// NewComplex gives the number re + i im.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{Re: re, Im: im} }

// add gives a + b. A product never feeds a sum here.
func (a Complex[T]) add(b Complex[T]) Complex[T] {
	return Complex[T]{a.Re + b.Re, a.Im + b.Im}
}

// sub gives a - b.
func (a Complex[T]) sub(b Complex[T]) Complex[T] {
	return Complex[T]{a.Re - b.Re, a.Im - b.Im}
}

// mul gives a * b. Each product is rounded before the sum, as in the Rust code.
func (a Complex[T]) mul(b Complex[T]) Complex[T] {
	return Complex[T]{
		T(a.Re*b.Re) - T(a.Im*b.Im),
		T(a.Re*b.Im) + T(a.Im*b.Re),
	}
}
