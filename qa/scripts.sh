F="--config ci/fast-build.toml"
mkdir -p pictures
cat > /tmp/high.txt <<'X'
@g1 = grid {"start":[500,-1000],"end":[500,1000],"name":"A"}
@g2 = grid {"start":[3500,-1000],"end":[3500,1000],"name":"B"}
@s = section {"start":[0,0],"end":[4000,0],"depth":50,"name":"Cut"}
crop {"view":"@s","region":[[0,29000],[4000,32000]]}
@c = dimension {"view":"@s","refs":[{"id":"@g1"},{"id":"@g2"}],"at":[2000,32100],"kind":"linear","orient":"horizontal"}
sheet {"number":"A1","name":"Test"}
place {"sheet":"A1","view":"@s","at":[210,165],"scale":50}
X
cat > /tmp/house.txt <<'X'
@g1 = grid {"start":[500,-1000],"end":[500,1000],"name":"A"}
@g2 = grid {"start":[3500,-1000],"end":[3500,1000],"name":"B"}
wall {"points":[[0,20],[4000,20]],"height":4200}
@s = section {"start":[0,0],"end":[4000,0],"depth":50,"name":"Whole"}
dimension {"view":"@s","refs":[{"id":"@g1"},{"id":"@g2"}],"at":[2000,6000]}
X
draw() {
  cargo run -q $F -p bimcraft-cli -- run --script /tmp/high.txt --cmd "export {\"format\":\"png\",\"path\":\"pictures/$1.png\",\"view\":\"A1\"}" &&
  cargo run -q $F -p bimcraft-cli -- run --script /tmp/house.txt --cmd "export {\"format\":\"png\",\"path\":\"pictures/$1-whole.png\",\"view\":\"Whole\"}"
}
