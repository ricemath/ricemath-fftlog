step "Go module and Ada package: final names and fixed fields"
# The Go module path, the Go package name and the Ada crate fields are fixed for users after the first release.
set -e
grep -qx 'module ricemath.com/fftlog' go/go.mod
grep -qx 'go 1.24' go/go.mod
grep -qx 'package fftlog' go/doc.go
grep -q '^// Package fftlog calculates' go/doc.go
if grep -q '^// Package fftlog' go/fftlog.go; then echo "package comment must be in go/doc.go only" >&2; exit 1; fi
grep -qF 'Module path: `ricemath.com/fftlog`. Package name: `fftlog`.' go/README.md
grep -qx 'name = "ricemath_fftlog"' ada/alire.toml
grep -qx 'version = "0.1.0"' ada/alire.toml
grep -qx 'licenses = "MIT OR Apache-2.0"' ada/alire.toml
grep -qx 'website = "https://ricemath.com/fftlog"' ada/alire.toml
grep -qx 'authors = \["Kevin J. Rice"\]' ada/alire.toml
