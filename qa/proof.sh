# The new tests on the branch, then on main's code (both must fail there), and pictures of both.
set -u
F="--config ci/fast-build.toml"
mkdir -p pictures
# A consultant's drawing: a grid of red lines, two blue footprints.
{
  printf '0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLAYER\n0\nLAYER\n2\nAXES\n70\n0\n62\n1\n6\nContinuous\n0\nLAYER\n2\nBASE\n70\n0\n62\n5\n6\nContinuous\n0\nENDTAB\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n'
  for x in 1500 3000 4500; do printf '0\nLINE\n8\nAXES\n10\n%s\n20\n-800\n11\n%s\n21\n5300\n' $x $x; done
  for y in 1500 3000; do printf '0\nLINE\n8\nAXES\n10\n-800\n20\n%s\n11\n6800\n21\n%s\n' $y $y; done
  box() { printf '0\nLWPOLYLINE\n8\nBASE\n90\n4\n70\n1\n10\n%s\n20\n%s\n10\n%s\n20\n%s\n10\n%s\n20\n%s\n10\n%s\n20\n%s\n' $1 $2 $3 $2 $3 $4 $1 $4; }
  box 1100 1100 1900 1900; box 4100 2600 4900 3400; box 2600 1100 3400 1900
  printf '0\nENDSEC\n0\nEOF\n'
} > /tmp/reference.dxf
cat > /tmp/floor.txt <<'X'
import_cad {"path":"/tmp/reference.dxf","view":"Level 1","position":"origin","units":"mm"}
floor {"boundary":[[0,0],[6000,0],[6000,4500],[0,4500]]}
wall {"points":[[0,0],[6000,0],[6000,4500],[0,4500]],"closed":true}
graphics {"view":"Level 1","categories":{"floor":{"projection":{"foreground":{"pattern":"Solid fill","color":[255,255,204]}},"transparency":60}}}
X
draw() { cargo run -q $F -p bimcraft-cli -- run --script /tmp/floor.txt --save pictures/$1.png --save pictures/$1.pdf --save pictures/$1.svg; }
draw after
cargo test --no-fail-fast $F -p bimcraft-core --lib -- cad_tests::a_floor_the_view cad_tests::a_plan_sees a_fill_the_view_sees; here=$?
git fetch -q --depth 1 https://github.com/IPedrax/bimcraft $(git ls-remote https://github.com/IPedrax/bimcraft main | cut -f1) || exit 1
git log -1 --oneline FETCH_HEAD
git checkout -q FETCH_HEAD -- crates/core/src && git checkout -q HEAD -- crates/core/src/cad_tests.rs
git checkout -q FETCH_HEAD -- crates/ui-egui/src
draw before
cargo test --no-fail-fast $F -p bimcraft-core --lib -- cad_tests::a_floor_the_view cad_tests::a_plan_sees | tee /tmp/before.txt
echo "with the change: exit $here"
[ $here -eq 0 ] && [ "$(grep -c '^test .* \.\.\. FAILED' /tmp/before.txt)" = 2 ]
