step "Assistant descriptions: examples, search questions, package copy"
cargo build --offline --locked --release --manifest-path capi/Cargo.toml
export RICEMATH_FFTLOG_LIB="$PWD/target/release/libricemath_fftlog_capi.so" PYTHONPATH=python
python3 tools/check_assistant.py pyrmathfftlog --self-test
python3 tools/check_assistant.py pyrmathfftlog
