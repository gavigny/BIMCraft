# The picture alone: a foundation plan with its footings dimensioned.
set -u
F="--config ci/fast-build.toml"
mkdir -p pictures
cat > /tmp/base.txt <<'X'
type {"category":"footing","name":"Pad 1200 x 900","width":1200,"depth":900}
type {"category":"stripfooting","name":"Strip 600","width":600,"depth":300}
strip_footing {"points":[[0,0],[6000,0],[6000,4000],[0,4000]],"closed":true,"type":"Strip 600"}
wall {"points":[[0,0],[6000,0],[6000,4000],[0,4000]],"closed":true}
structural_column {"at":[3000,2000]}
@pad = footing {"at":[3000,2000],"type":"Pad 1200 x 900"}
@strip = strip_footing {"points":[[8000,0],[8000,4000]],"type":"Strip 600"}
dimension {"level":"Level 1","refs":[{"id":"@pad","face":"start"},{"id":"@pad","face":"end"}],"at":[3000,1000]}
dimension {"level":"Level 1","refs":[{"id":"@pad","face":"left"},{"id":"@pad","face":"right"}],"at":[1800,2000]}
dimension {"level":"Level 1","refs":[{"id":"@strip.ids.0","face":"left"},{"id":"@strip.ids.0","face":"right"}],"at":[8000,4700]}
dimension {"level":"Level 1","refs":[{"id":"@pad","face":"end"},{"id":"@strip.ids.0","face":"left"}],"at":[5000,-900]}
X
cargo run -q $F -p bimcraft-cli -- run --script /tmp/base.txt --cmd 'export {"format":"png","path":"pictures/after.png","view":"Level 1"}'
# The same, without the dimensions between two kinds, if one of them is refused.
grep -v "^dimension" /tmp/base.txt > /tmp/plain.txt
cargo run -q $F -p bimcraft-cli -- run --script /tmp/plain.txt --cmd 'elements {"category":"stripfooting"}' --cmd 'export {"format":"png","path":"pictures/plain.png","view":"Level 1"}'
ls -l pictures
