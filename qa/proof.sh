set -u
. qa/scripts.sh
draw after; drew=$?
cargo test --no-fail-fast $F -p bimcraft-core --lib -- tag_ section framing_tag window_units; here=$?
echo "with the change: exit $here, drew $drew"; [ $here -eq 0 ] && [ $drew -eq 0 ]
