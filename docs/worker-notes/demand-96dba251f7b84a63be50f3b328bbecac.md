Plan: port fft.rs/transform.rs to blood/fftlog; check existing blood files first.
Decision: port fft.rs to fft.blood (+tests); transform needs coefficients (gamma+coefficient, ~580 lines, not in chain yet) -> option (b), no transform.blood.
