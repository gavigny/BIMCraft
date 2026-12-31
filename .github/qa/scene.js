// The commands of a small framing plan and its pictures: the columns under Level 2, the beams that hang from it, one over its cut plane.
const out=[];const c=(id,p)=>out.push(id+' '+JSON.stringify(p));
c('type',{category:'beam',name:'B1',width:250,depth:500});c('type',{category:'beam',name:'B2',width:150,depth:300});
const xs=[0,6000,12000],ys=[0,5000];
for(const x of xs)for(const y of ys)c('structural_column',{at:[x,y],level:'Level 2'});
for(const y of ys)for(let i=0;i<2;i++)c('beam',{points:[[xs[i],y],[xs[i+1],y]],level:'Level 2',type:'B1'});
for(const x of xs)c('beam',{points:[[x,0],[x,5000]],level:'Level 2',type:'B1'});
for(const x of [2000,4000,8000,10000])c('beam',{points:[[x,0],[x,5000]],level:'Level 2',type:'B2'});
c('beam',{points:[[0,2500],[6000,2500]],level:'Level 2',type:'B2',offset:2800});
c('tag',{category:'beam',level:'Level 2'});
for(const detail of ['medium','coarse']){c('detail',{view:'Level 2',detail});c('render',{view:'Level 2',path:process.argv[2]+'-'+detail+'.png',width:1400,height:720});}
console.log(out.join('\n'));
