F="--config ci/fast-build.toml"
mkdir -p pictures
cat > /tmp/leader.txt <<'X'
@v = drafting_view {"name":"Detail","scale":10,"crop":[[-60,-30],[330,370]]}
@a = detail_line {"view":"@v","start":[0,0],"end":[0,30]}
@b = detail_line {"view":"@v","start":[200,0],"end":[200,30]}
dimension_type {"name":"Custom","background":"transparent"}
@d = dimension {"view":"@v","refs":[{"id":"@a"},{"id":"@b"}],"at":[100,100],"type":"Custom"}
dimension_text {"id":"@d","segment":0,"below":"BELOW LABEL","offset":[20,220]}
X
draw() {
  cargo run -q $F -p bimcraft-cli -- run --script /tmp/leader.txt --cmd "export {\"format\":\"png\",\"path\":\"pictures/$1-transparent.png\",\"view\":\"Detail\"}" &&
  cargo run -q $F -p bimcraft-cli -- run --script /tmp/leader.txt --cmd 'dimension_type {"name":"Custom","background":"opaque"}' --cmd "export {\"format\":\"png\",\"path\":\"pictures/$1-opaque.png\",\"view\":\"Detail\"}"
}
