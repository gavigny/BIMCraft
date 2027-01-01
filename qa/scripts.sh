F="--config ci/fast-build.toml"
mkdir -p pictures
cat > /tmp/cut.txt <<'X'
@w = wall {"points":[[2000,-1000],[2000,6000]],"height":3000}
@s = section {"name":"Cut","start":[0,0],"end":[4000,0],"depth":50}
crop {"view":"@s","region":[[0,0],[4000,2500]]}
X
TAG='tag {"view":"Cut","ids":[ID],"offset":[700,300],"leader":true}'
draw() {
  cargo run -q $F -p bimcraft-cli -- run --script /tmp/cut.txt --cmd 'elements {"category":"wall"}' | tee /tmp/walls.txt
  local id; id=$(grep -o '"id": *[0-9]*' /tmp/walls.txt | head -1 | grep -o '[0-9]*$')
  cargo run -q $F -p bimcraft-cli -- run --script /tmp/cut.txt --cmd "${TAG/ID/$id}" --cmd "export {\"format\":\"png\",\"path\":\"pictures/$1.png\",\"view\":\"Cut\"}"
}
