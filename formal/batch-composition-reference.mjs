// Source-free bounded composition model, not execution of the actual launcher.
const worlds = [[]];
for (let n = 1; n <= 3; n++) for (let k = 0; k < 5 ** n; k++) {
  let x = k;
  const a = [];
  for (let i = 0; i < n; i++) { a.push(x % 5); x = Math.floor(x / 5); }
  worlds.push(a);
}
// Input identity: accepted, ASCII unresolved, unsupported, Unicode unresolved, absent.
const verdict = [0, 1, 2, 1, 2];
const report = xs => ({status: xs.reduce((a,x) => Math.max(a,verdict[x]),0), diags:xs.filter(x=>verdict[x]!==0)});
const oracle = xs => ({status: xs.some(x=>x===2||x===4)?2:xs.some(x=>x===1||x===3)?1:0, diags:xs.flatMap(x=>x===0?[]:[x])});
const equal = (a,b) => JSON.stringify(a)===JSON.stringify(b);
let pairs=0;
const controls=[0,0,0,0];
for (const a of worlds) for (const b of worlds) {
  const x=report(a), y=report(b), z=oracle(a.concat(b));
  const composed={status:Math.max(x.status,y.status),diags:x.diags.concat(y.diags)};
  if (!equal(composed,z)) throw Error("composition disagreement");
  pairs++;
  const mutants=[
    {status:Math.min(x.status,y.status),diags:composed.diags},
    {status:composed.status,diags:y.diags.concat(x.diags)},
    {status:composed.status,diags:[...new Set(composed.diags)]},
    {status:composed.status,diags:composed.diags.map(i=>i===3?1:i===4?2:i)}
  ];
  mutants.forEach((m,i)=>{if(!equal(m,z))controls[i]++});
}
if (worlds.length!==156 || pairs!==24336 || !equal(controls,[9568,22368,21296,22736])) throw Error("incomplete enumeration or mutation controls");
console.log(JSON.stringify({scope:"ABSTRACT_MODEL_ONLY",worlds:worlds.length,pairs,mutationCounterexamples:controls}));
