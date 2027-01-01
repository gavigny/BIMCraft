set -u
. qa/scripts.sh
draw after; drew=$?
cargo test --no-fail-fast $F -p bimcraft-core --lib -- section_dimension dimension_tests drawing_plane sheet render; here=$?
echo "with the change: exit $here, drew $drew"; [ $here -eq 0 ] && [ $drew -eq 0 ]
