# The new tests on the branch, then on main's code (they must fail there), and a picture: a foundation plan with its footings dimensioned.
set -u
F="--config ci/fast-build.toml"
mkdir -p pictures
cat > /tmp/base.txt <<'X'
type {"category":"footing","name":"Pad 1200 x 900","width":1200,"depth":900}
type {"category":"stripfooting","name":"Strip 600","width":600,"depth":300}
strip_footing {"points":[[0,0],[6000,0],[6000,4000],[0,4000]],"closed":true,"type":"Strip 600"}
wall {"points":[[0,0],[6000,0],[6000,4000],[0,4000]],"closed":true}
structural_column {"at":[3000,2000]}
X
cat > /tmp/dims.txt <<'X'
@pad = footing {"at":[3000,2000],"type":"Pad 1200 x 900"}
@strip = strip_footing {"points":[[8000,0],[8000,4000]],"type":"Strip 600"}
dimension {"refs":[{"id":"@pad","face":"start"},{"id":"@pad","face":"end"}],"at":[3000,1000]}
dimension {"refs":[{"id":"@pad","face":"left"},{"id":"@pad","face":"right"}],"at":[1800,2000]}
dimension {"refs":[{"id":"@strip","face":"left"},{"id":"@strip","face":"right"}],"at":[8000,4700]}
dimension {"refs":[{"id":"@pad","face":"end"},{"id":"@strip","face":"left"}],"at":[5000,-900]}
X
E='export {"format":"png","path":"pictures/after.png","view":"Level 1"}'
cargo run -q $F -p bimcraft-cli -- run --script /tmp/base.txt --script /tmp/dims.txt --cmd "$E"; drew=$?
cargo test --no-fail-fast $F -p bimcraft-core --lib -- dimension_tests oracle_tests::a_point_finds; here=$?
git fetch -q --depth 1 https://github.com/IPedrax/bimcraft $(git ls-remote https://github.com/IPedrax/bimcraft main | cut -f1) || exit 1
git log -1 --oneline FETCH_HEAD
git checkout -q FETCH_HEAD -- crates/core/src && git checkout -q HEAD -- crates/core/src/dimension_tests.rs
cargo run -q $F -p bimcraft-cli -- run --script /tmp/base.txt --script /tmp/dims.txt --cmd "$E" 2>&1 | tail -2 | tee pictures/before.txt
cargo test --no-fail-fast $F -p bimcraft-core --lib -- dimension_tests | tee /tmp/before.txt
echo "with the change: exit $here, drew $drew"
[ $here -eq 0 ] && [ $drew -eq 0 ] && [ "$(grep -c '^test .* \.\.\. FAILED' /tmp/before.txt)" = 4 ]
