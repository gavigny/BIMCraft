# Pictures alone: Level 1 and Level 2 on main and on the branch.
set -eu
F="--config ci/fast-build.toml"
mkdir -p pictures
cat > /tmp/tower.txt <<'X1'
level {"name":"Above","elevation":6200}
wall {"points":[[0,0],[9000,0],[9000,4000],[0,4000]],"closed":true}
wall {"points":[[0,0],[9000,0],[9000,4000],[0,4000]],"closed":true,"level":"Level 2"}
@a = structural_column {"at":[2300,1800],"level":"Level 1","top_level":"Above"}
@b = structural_column {"at":[6700,1800],"level":"Level 1","top_level":"Above"}
tag {"ids":["@a","@b"],"level":"Level 2","label":"Type","offset":[0,700]}
X1
draw() {
  cargo run -q $F -p bimcraft-cli -- run --script /tmp/tower.txt \
    --cmd "export {\"format\":\"png\",\"path\":\"pictures/$1-level-1.png\",\"view\":\"Level 1\"}" \
    --cmd "export {\"format\":\"png\",\"path\":\"pictures/$1-level-2.png\",\"view\":\"Level 2\"}"
}
draw after
git fetch -q --depth 1 https://github.com/IPedrax/bimcraft main
git checkout -q FETCH_HEAD -- crates/core/src
draw before
