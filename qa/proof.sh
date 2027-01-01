# The new tests on the branch, then on main's code (they must fail there), and pictures of both: Level 1 and Level 2.
set -u
F="--config ci/fast-build.toml"
mkdir -p pictures
cat > /tmp/tower.txt <<'X'
level {"name":"Above","elevation":6200}
wall {"points":[[0,0],[6000,0],[6000,4000],[0,4000]],"closed":true}
wall {"points":[[0,0],[6000,0],[6000,4000],[0,4000]],"closed":true,"level":"Level 2"}
@a = structural_column {"at":[2000,2000],"level":"Level 1","top_level":"Above"}
@b = structural_column {"at":[4000,2000],"level":"Level 1","top_level":"Above"}
tag {"ids":["@a","@b"],"level":"Level 2","label":"Type","offset":[300,500]}
X
draw() {
  cargo run -q $F -p bimcraft-cli -- run --script /tmp/tower.txt \
    --cmd "export {\"format\":\"png\",\"path\":\"pictures/$1-level-1.png\",\"view\":\"Level 1\"}" \
    --cmd "export {\"format\":\"png\",\"path\":\"pictures/$1-level-2.png\",\"view\":\"Level 2\"}"
}
draw after
cargo test --no-fail-fast $F -p bimcraft-core --test tags_on_other_levels; here=$?
git fetch -q --depth 1 https://github.com/IPedrax/bimcraft $(git ls-remote https://github.com/IPedrax/bimcraft main | cut -f1) || exit 1
git log -1 --oneline FETCH_HEAD
git checkout -q FETCH_HEAD -- crates/core/src
draw before
cargo test --no-fail-fast $F -p bimcraft-core --test tags_on_other_levels | tee /tmp/before.txt
echo "with the change: exit $here"
[ $here -eq 0 ] && [ "$(grep -c '^test .* FAILED' /tmp/before.txt)" -ge 5 ]
