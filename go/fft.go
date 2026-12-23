package fftlog

import (
	"math"
	"math/bits"
)

// twiddles is the number of unit complex numbers that one pass of radix computes on the stack.
const twiddles = 64

// sizeFloat gives n as float64 with the fold of src/fft.rs: bytes from the top, each step
// value*256 + byte, so that the rounding is the same as in the Rust code.
func sizeFloat(n int) float64 {
	u := uint64(n)
	value := 0.0
	for i := 7; i >= 0; i-- {
		value = value*256.0 + float64(byte(u>>(8*uint(i))))
	}
	return value
}

// isPow2 reports whether n is a power of two (0 is not).
func isPow2(n int) bool { return n > 0 && n&(n-1) == 0 }

// workLen gives the work length of a transform of n points: 0 for a power of two, else
// twice the next power of two of 2n-1. ok is false for n = 0 or when a size overflows.
func workLen(n int) (length int, ok bool) {
	if n <= 0 {
		return 0, false
	}
	if isPow2(n) {
		return 0, true
	}
	if n > math.MaxInt/2 {
		return 0, false
	}
	m := 2*n - 1
	if m > 1<<(bits.UintSize-2) {
		return 0, false
	}
	p := 1
	for p < m {
		p *= 2
	}
	if p > math.MaxInt/2 {
		return 0, false
	}
	return p * 2, true
}

// cis gives cos(angle) + i sin(angle), each part rounded once to T.
func cis[T Float](angle float64) Complex[T] {
	return Complex[T]{fromF64[T](math.Cos(angle)), fromF64[T](math.Sin(angle))}
}

// bitReverse puts data in bit-reversed order. The length is a power of two.
func bitReverse[T Float](data []Complex[T]) {
	n := len(data)
	j := 0
	for i := 1; i < n; i++ {
		bit := n / 2
		for j&bit != 0 {
			j ^= bit
			bit /= 2
		}
		j ^= bit
		if i < j {
			data[i], data[j] = data[j], data[i]
		}
	}
}

// butterflies runs the passes of the radix-two transform on data in bit-reversed order.
func butterflies[T Float](data []Complex[T], inverse bool) {
	n := len(data)
	for width := 2; width <= n; width *= 2 {
		half := width / 2
		tau := -2 * math.Pi
		if inverse {
			tau = 2 * math.Pi
		}
		step := tau / sizeFloat(width)
		for first := 0; first < half; {
			count := min(half-first, twiddles)
			last := first + count
			var twiddle [twiddles]Complex[T]
			for k := 0; k < count; k++ {
				twiddle[k] = cis[T](step * sizeFloat(first+k))
			}
			for start := 0; start+width <= n; start += width {
				left := data[start+first : start+last]
				right := data[start+half+first : start+half+last]
				for k := range left {
					v := right[k].mul(twiddle[k])
					u := left[k]
					left[k] = u.add(v)
					right[k] = u.sub(v)
				}
			}
			first = last
		}
		if width == n {
			break
		}
	}
}

// radix is the in-place radix-two transform. The length must be a power of two, else ok is false.
// The inverse transform divides by the length.
func radix[T Float](data []Complex[T], inverse bool) bool {
	n := len(data)
	if !isPow2(n) {
		return false
	}
	bitReverse(data)
	butterflies(data, inverse)
	if inverse {
		scale := fromF64[T](1.0 / sizeFloat(n))
		for i := range data {
			data[i].Re *= scale
			data[i].Im *= scale
		}
	}
	return true
}

// bluestein is the transform of any length with a chirp and a convolution of power-of-two size.
func bluestein[T Float](data, work []Complex[T]) bool {
	n := len(data)
	needed, ok := workLen(n)
	if !ok || len(work) < needed {
		return false
	}
	m := needed / 2
	a, b := work[:m], work[m:needed]
	clear(a)
	clear(b)
	size := sizeFloat(n)
	index := 0.0
	for j, v := range data {
		angle := math.Pi * math.Remainder(index*index, 2.0*size) / size
		chirp := cis[T](angle)
		a[j] = v.mul(Complex[T]{chirp.Re, -chirp.Im})
		b[j] = chirp
		if j != 0 {
			b[m-j] = chirp
		}
		index++
	}
	if !radix(a, false) || !radix(b, false) {
		return false
	}
	for i := range a {
		a[i] = a[i].mul(b[i])
	}
	if !radix(a, true) {
		return false
	}
	index = 0.0
	for i := range data {
		angle := -math.Pi * math.Remainder(index*index, 2.0*size) / size
		data[i] = a[i].mul(cis[T](angle))
		index++
	}
	return true
}

// fftTransform runs the discrete Fourier transform of data in place; the inverse one divides by
// the length. The work slice must hold workLen(len(data)) values. ok is false when it does not.
func fftTransform[T Float](data, work []Complex[T], inverse bool) bool {
	if isPow2(len(data)) {
		return radix(data, inverse)
	}
	if inverse {
		for i := range data {
			data[i].Im = -data[i].Im
		}
	}
	if !bluestein(data, work) {
		return false
	}
	if inverse {
		scale := fromF64[T](1.0 / sizeFloat(len(data)))
		for i := range data {
			data[i].Re *= scale
			data[i].Im = T(-data[i].Im) * scale
		}
	}
	return true
}
