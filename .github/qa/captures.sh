set -e
cp .github/qa/captures_title.rs crates/ui-egui/src/tests/captures_title.rs
printf '\nmod captures_title;\n' >> crates/ui-egui/src/tests.rs
shot() { mkdir -p results/$1; CAPTURES_PR=$PWD/results/$1 cargo test --locked -p bimcraft-ui-egui --lib --config ci/fast-build.toml -- captures_title::; }
shot after
python3 .github/qa/old_frame.py
shot before
