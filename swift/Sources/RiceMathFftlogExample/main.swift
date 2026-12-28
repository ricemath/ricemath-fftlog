import RiceMathFftlog

print(try Fftlog.hypot(3.0, 4.0))
print(try Fftlog.logGrid(center: 1.0, dln: 0.5, n: 3))
do {
    _ = try Fftlog.logGrid(center: -1.0, dln: 0.5, n: 4)
} catch let error as FftlogError {
    print(error.kind, error.argument, error.reason)
}
