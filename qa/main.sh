set -u
. qa/scripts.sh
. qa/to-main.sh
git checkout -q HEAD -- crates/core/src/tag_section_tests.rs
draw before && echo "main tags it" || echo "refused on main"
cargo test --no-fail-fast $F -p bimcraft-core --lib -- tag_section | tee /tmp/before.txt
[ "$(grep -c '^test .* \.\.\. FAILED' /tmp/before.txt)" = 2 ]
