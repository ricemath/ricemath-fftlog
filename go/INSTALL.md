# Install the Go module

The module path is `ricemath.com/fftlog`. It uses the Go standard library only. Use Go 1.24 or newer.

```text
go get ricemath.com/fftlog@latest
```

Until the first release, use the module from a clone. In your `go.mod` add:

```text
require ricemath.com/fftlog v0.1.0
replace ricemath.com/fftlog => ../ricemath-fftlog/go
```

The sub-package `ricemath.com/fftlog/cgo` needs cgo and the C library of `capi/`. See `docs/go.md`.
