set -u
. qa/scripts.sh
. qa/to-main.sh
git checkout -q HEAD -- crates/core/src/units_tests.rs
draw before
cargo test --no-fail-fast $F -p bimcraft-core --lib -- units_tests | tee /tmp/before.txt
[ "$(grep -c '^test .* \.\.\. FAILED' /tmp/before.txt)" = 1 ]
