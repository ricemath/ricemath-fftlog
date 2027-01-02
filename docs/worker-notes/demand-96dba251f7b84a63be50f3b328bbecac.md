Plan: port fft.rs/transform.rs to blood/fftlog; check existing blood files first.
Decision: port fft.rs to fft.blood (+tests); transform needs coefficients (gamma+coefficient, ~580 lines, not in chain yet) -> option (b), no transform.blood.
fft.blood + fft_tests pass; next transform.blood (fht_scratch_len only), table, check lines
