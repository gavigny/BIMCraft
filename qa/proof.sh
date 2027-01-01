# The new tests on main's core (three must fail, the rest pass), then pictures of both.
set -u
F="--config ci/fast-build.toml"
mkdir -p pictures
cat > /tmp/grids.txt <<'X'
grid {"name":"A","start":[0,0],"end":[0,9000]}
grid {"name":"B","start":[6000,0],"end":[6000,9000]}
grid {"name":"1","start":[-1500,1500],"end":[7500,1500]}
grid {"name":"2","start":[-1500,7500],"end":[7500,7500]}
wall {"points":[[0,1500],[6000,1500],[6000,7500],[0,7500],[0,1500]]}
X
cargo run -q $F -p bimcraft-cli -- run --script /tmp/grids.txt --save pictures/before.png
cargo run -q $F -p bimcraft-cli -- run --script /tmp/grids.txt --cmd 'graphics {"categories":{"grid":{"heads":"end"}}}' --save pictures/after.png
cargo test --no-fail-fast $F -p bimcraft-core --test grid_types; here=$?
git fetch -q --depth 1 https://github.com/IPedrax/bimcraft $(git ls-remote https://github.com/IPedrax/bimcraft main | cut -f1) || exit 1
git log -1 --oneline FETCH_HEAD
git checkout -q FETCH_HEAD -- crates/core/src
cargo test --no-fail-fast $F -p bimcraft-core --test grid_types | tee /tmp/before.txt
echo "with the change: exit $here"
[ $here -eq 0 ] && [ "$(grep -c '^test .* \.\.\. FAILED' /tmp/before.txt)" = 3 ]
