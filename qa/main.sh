set -u
. qa/scripts.sh
. qa/to-main.sh
git checkout -q HEAD -- crates/core/src/section_dimension_tests.rs
draw before
cargo test --no-fail-fast $F -p bimcraft-core --lib -- section_dimension | tee /tmp/before.txt
[ "$(grep -c '^test .* \.\.\. FAILED' /tmp/before.txt)" = 3 ]
