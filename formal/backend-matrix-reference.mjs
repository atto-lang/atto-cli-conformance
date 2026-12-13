// Source-free finite-state reference model; never certifies actual CI receipts.
function verifyMatrix(){
  const names=["js","forge","llvm","java","net","cranelift","rust"];
  // Each enum is an abstract observation, not a fabricated receipt.
  const states=["exact-main-pass","candidate-only","stale","not-executed","unsupported","failed"];
  const required=new Set(names);
  const gate=rows=>rows.length===names.length && new Set(rows.map(r=>r.name)).size===names.length && rows.every(r=>required.has(r.name)&&r.state==="exact-main-pass");
  const model=vector=>vector.every(x=>x===0);
  const mutations=[
    rows=>rows.some(r=>r.state==="exact-main-pass"),
    rows=>rows.every(r=>r.state==="exact-main-pass"||r.state==="candidate-only"),
    rows=>rows.filter(r=>r.state!=="not-executed").every(r=>r.state==="exact-main-pass"),
    rows=>rows.every(r=>r.state==="exact-main-pass"||r.state==="stale")
  ];
  let checked=0,accepted=0;const witnesses=mutations.map(()=>0);
  const assert=(v,m)=>{if(!v)throw new Error(m)};
  for(let i=0;i<states.length**names.length;i++){
    let x=i;const v=names.map(()=>{const d=x%states.length;x=Math.floor(x/states.length);return d});
    const rows=names.map((name,j)=>({name,state:states[v[j]]}));
    const expected=model(v),actual=gate(rows);
    assert(actual===expected,"matrix disagreement");
    assert(gate([...rows].reverse())===actual,"ordering dependency");
    checked++;if(actual)accepted++;
    mutations.forEach((m,j)=>{if(m(rows)!==expected)witnesses[j]++});
  }
  const good=names.map(name=>({name,state:states[0]}));
  let rosterChecks=0;
  for(let i=0;i<good.length;i++){
    assert(!gate(good.filter((_,j)=>i!==j)),"missing backend accepted");rosterChecks++;
    assert(!gate([...good.slice(0,i),good[(i+1)%good.length],...good.slice(i+1)]),"duplicate accepted");rosterChecks++;
    assert(!gate(good.map((r,j)=>j===i?{name:"wasm-host",state:states[0]}:r)),"host substituted for compiler");rosterChecks++;
  }
  assert(accepted===1&&witnesses.every(n=>n>0),"vacuous proof");
  return {scope:"ABSTRACT_MODEL_ONLY",checked,accepted,rosterChecks,mutationCounterexamples:witnesses};
}
console.log(JSON.stringify(verifyMatrix()));
