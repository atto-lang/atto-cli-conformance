// Source-free finite-state model, not an executable qualification receipt.
function verifyMigration(){
  const entries=[null,"a:100644","b:100644","a:100755"];
  const merge=(base,main,branch)=>main===branch?{ok:true,value:main}:main===base?{ok:true,value:branch}:branch===base?{ok:true,value:main}:{ok:false};
  // Independent oracle: take the set of distinct edits relative to base.
  const oracle=(b,m,h)=>{
    const edits=new Set([m,h].filter(v=>v!==b));
    return edits.size>1?{ok:false}:{ok:true,value:edits.size===0?b:[...edits][0]};
  };
  const eq=(a,b)=>a.ok===b.ok&&(!a.ok||a.value===b.value);
  const assert=(v,m)=>{if(!v)throw Error(m)};
  const rows=[];let conflicts=0;
  for(const b of entries)for(const m of entries)for(const h of entries){
    const r=merge(b,m,h);assert(eq(r,oracle(b,m,h)),"oracle mismatch");
    assert(eq(r,merge(b,h,m)),"order dependent");
    if(!r.ok)conflicts++;
    rows.push([b,m,h]);
  }
  let pairs=0;for(const a of rows)for(const b of rows){
    const result=[merge(...a),merge(...b)];
    const expected=[oracle(...a),oracle(...b)];
    assert(result.every((r,i)=>eq(r,expected[i])),"two path mismatch");
    pairs++;
  }
  const mutants=[
    (b,m,h)=>({ok:true,value:h}),
    (b,m,h)=>({ok:true,value:m}),
    (b,m,h)=>merge(b?.split(":")[0]??null,m?.split(":")[0]??null,h?.split(":")[0]??null)
  ];
  const witnesses=mutants.map(fn=>rows.filter(r=>!eq(fn(...r),oracle(...r))).length);
  assert(witnesses.every(x=>x>0),"missing mutation witnesses");
  const resolve=(source,ref)=>{
    const parts=source.split("/").slice(0,-1);
    for(const p of ref.split("/")){
      if(p===".."){if(!parts.length)throw Error("outside root");parts.pop();}
      else if(p!==".")parts.push(p);
    }
    return parts.join("/");
  };
  let paths=0;
  for(const dir of ["src","tests","src/bin","tests/sub"]){
    for(const filename of ["input.txt","sample.atto","minimal.elf"]){
      const old=`${dir}/test.rs`, moved=`cli/${old}`, prefix="../".repeat(dir.split("/").length), ref=prefix+"examples/"+filename;
      assert(resolve(old,ref)===`examples/${filename}`,"original path");
      assert(resolve(moved,"../"+ref)===resolve(old,ref),"relocation changed fixture identity");
      assert(resolve(moved,ref)!==resolve(old,ref),"missing relocation mutant");
      paths++;
    }
  }
  return {scope:"BOUNDED_ABSTRACT_MODEL",singlePathCases:rows.length,conflicts,twoPathCases:pairs,fixtureCases:paths,mutationWitnesses:witnesses};
}
console.log(JSON.stringify(verifyMigration()));
