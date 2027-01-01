step "Blood: native workspace check, lint, unit tests and check member build"
bash blood/gate.sh

step "Repository pages and files after native language checks"
python3 -I tools/check_pages.py
python3 -I tools/check_basics.py
