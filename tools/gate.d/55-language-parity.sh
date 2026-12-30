step "Language parity: functions of the C header in each language, library names, C page"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
cargo build --offline --locked --release --manifest-path capi/Cargo.toml
python3 -I tools/check_language_functions.py --exports target/release/libricemath_fftlog_capi.so
python3 -I tools/check_c_page.py target/release
