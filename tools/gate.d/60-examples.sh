step "Examples page: each example runs and its output matches the page"
examples_tmp=$(mktemp -d)
python3 -I tools/check_examples.py "$examples_tmp"
for expected in "$examples_tmp"/*.expected; do
  example=$(basename "$expected" .expected)
  cargo run --offline --locked $J --quiet --example "$example" > "$examples_tmp/$example.actual"
  diff "$expected" "$examples_tmp/$example.actual"
done
