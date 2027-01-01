F="--config ci/fast-build.toml"
mkdir -p pictures
cat > /tmp/detail.txt <<'X'
units {"length":"ft-in","decimals":3}
@v = drafting_view {"name":"Detail","scale":4}
dimension_type {"name":"Eighths","units":"ft-in","decimals":3}
@a = detail_line {"view":"@v","start":[0,0],"end":[0,60]}
@b = detail_line {"view":"@v","start":[50,0],"end":[50,60]}
@c = detail_line {"view":"@v","start":[193,0],"end":[193,60]}
detail_line {"view":"@v","start":[0,0],"end":[193,0]}
detail_line {"view":"@v","start":[0,60],"end":[193,60]}
dimension {"view":"@v","refs":[{"id":"@a"},{"id":"@b"},{"id":"@c"}],"at":[100,90]}
dimension {"view":"@v","type":"Eighths","refs":[{"id":"@a"},{"id":"@b"},{"id":"@c"}],"at":[100,120]}
text {"view":"@v","text":"Project units","at":[215,94]}
text {"view":"@v","text":"Type: ft-in, 1/8 inch","at":[215,124]}
X
draw() { cargo run -q $F -p bimcraft-cli -- run --script /tmp/detail.txt --cmd 'elements {"category":"dimension"}' --cmd "export {\"format\":\"png\",\"path\":\"pictures/$1.png\",\"view\":\"Detail\"}"; }
