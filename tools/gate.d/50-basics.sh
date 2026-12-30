step "Basics: repository rules, parts list, pkg-config file"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
cargo build --offline --locked --release --manifest-path capi/Cargo.toml
basics_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-fftlog-capi "$basics_tmp/capi.cdx.json"
python3 -c 'import json,sys; assert json.load(open(sys.argv[1]))["bomFormat"]=="CycloneDX"' "$basics_tmp/capi.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/include/*.h "$basics_tmp/pkg/include/"
cp target/release/libricemath_fftlog_capi.so "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" ricemath_fftlog_capi
export PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig"
# shellcheck disable=SC2046
gcc -std=c99 capi/examples/grid.c $(pkg-config --cflags --libs ricemath_fftlog_capi) -o "$basics_tmp/grid"
LD_LIBRARY_PATH="$basics_tmp/pkg/lib" "$basics_tmp/grid" > /dev/null
