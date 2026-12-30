step "Lint script: self test, then every language other than Rust and Python"
sh tests/lint/lint_script_test.sh
sh tools/lint.sh --all
