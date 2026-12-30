step "Guide: the example of docs/guide/numbers-with-an-uncertainty.md"
guide_tmp=$(mktemp -d)
cargo run --offline --locked --release --example uncertainty_guide > "$guide_tmp/out.txt"
python3 -I - "$guide_tmp/out.txt" <<'PY'
import pathlib, sys
page = pathlib.Path("docs/guide/numbers-with-an-uncertainty.md").read_text()
block = page.split("```text\n", 1)[1].split("```", 1)[0]
source = pathlib.Path("examples/uncertainty_guide.rs").read_text().rstrip()
assert source in page, "the example on the page differs from the file"
got = pathlib.Path(sys.argv[1]).read_text()
assert block == got, "the output on the page differs from the output of the example"
PY
