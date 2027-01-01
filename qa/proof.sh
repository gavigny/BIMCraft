set -u
. qa/scripts.sh
draw after; drew=$?
cargo test --no-fail-fast $F -p bimcraft-core --lib -- dimension_tests; here=$?
echo "with the change: exit $here, drew $drew"; [ $here -eq 0 ] && [ $drew -eq 0 ]
