# The new tests on the branch, then on main's code (they must fail there), and the report's own script: its plan as a picture and as a PDF.
set -u
F="--config ci/fast-build.toml"
mkdir -p pictures
cat > /tmp/repeat.txt <<'X1'
family {"name":"Disc","category":"annotation","types":{"Default":{}},"symbols":[{"dot":{"centre":[0,0],"radius":0.5}}]}
@a = annotation {"view":"Level 1","family":"Disc","at":[0,0]}
@g = create_group {"name":"Sample","ids":["@a"],"origin":[0,0],"only":"detail"}
annotation {"view":"Level 1","family":"Disc","at":[1000,0]}
detail_line {"view":"Level 1","start":[0,400],"end":[1100,400]}
repeating_detail {"view":"Level 1","type":"Sample","start":[100,400],"end":[1100,400],"spacing":250}
X1
# A beam's section: its bars as symbols, the stirrup as a line.
cat > /tmp/bars.txt <<'X1'
scale {"view":"Level 1","scale":10}
family {"name":"Bar","category":"annotation","options":{"scale_with_view":false},"types":{"20M":{}},"symbols":[{"dot":{"centre":[0,0],"radius":10}}]}
@a = annotation {"view":"Level 1","family":"Bar","at":[-5000,0]}
@g = create_group {"name":"Bar 20M","ids":["@a"],"origin":[-5000,0],"only":"detail"}
delete {"ids":["@g"]}
detail_line {"view":"Level 1","points":[[0,0],[400,0],[400,600],[0,600]],"closed":true}
detail_line {"view":"Level 1","points":[[40,40],[360,40],[360,560],[40,560]],"closed":true}
repeating_detail {"view":"Level 1","type":"Bar 20M","start":[60,60],"end":[340,60],"spacing":70}
repeating_detail {"view":"Level 1","type":"Bar 20M","start":[60,540],"end":[340,540],"spacing":140}
X1
draw() {
  cargo run -q $F -p bimcraft-cli -- run --script /tmp/repeat.txt \
    --cmd "export {\"format\":\"png\",\"path\":\"pictures/$1-report.png\",\"view\":\"Level 1\"}" \
    --cmd "export {\"views\":[\"Level 1\"],\"path\":\"pictures/$1-report.pdf\",\"format\":\"pdf\",\"combine\":true,\"overwrite\":true}" &&
  cargo run -q $F -p bimcraft-cli -- run --script /tmp/bars.txt \
    --cmd "export {\"format\":\"png\",\"path\":\"pictures/$1-bars.png\",\"view\":\"Level 1\"}"
}
draw after; drew=$?
cargo test --no-fail-fast $F -p bimcraft-core --test repeated_symbols; here=$?
git fetch -q --depth 1 https://github.com/IPedrax/bimcraft $(git ls-remote https://github.com/IPedrax/bimcraft main | cut -f1) || exit 1
git log -1 --oneline FETCH_HEAD
git checkout -q FETCH_HEAD -- crates/core/src
draw before
cargo test --no-fail-fast $F -p bimcraft-core --test repeated_symbols | tee /tmp/before.txt
echo "with the change: exit $here, drew $drew"
[ $here -eq 0 ] && [ $drew -eq 0 ] && [ "$(grep -c '^test .* \.\.\. FAILED' /tmp/before.txt)" = 6 ]
