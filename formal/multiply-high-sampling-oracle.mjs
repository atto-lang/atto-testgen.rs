// Exhaustive 8-bit analogue of the inclusive multiply-high sampler; 64-bit boundary checks.
// For width w in [1,2^64], 0 <= x < 2^64 gives 0 <= floor(x*w/2^64) < w;
// product fits u128. This is an arithmetic argument, not a machine-checked Rust proof.
// Run: node formal/multiply-high-sampling-oracle.mjs
function samplingAudit(){
  let checked=0,mutants={omitInclusiveWidth:0,truncateProduct:0,wrongShift:0};
  // Exhaust all unsigned words and signed intervals in an eight-bit analogue.
  const N=256;
  for(let lo=-128;lo<=127;lo++)for(let hi=lo;hi<=127;hi++){
    const w=hi-lo+1;let previous=lo,counts=new Uint16Array(w);
    for(let x=0;x<N;x++){
      const v=lo+Math.floor(x*w/N);
      if(v<lo||v>hi||v<previous)throw Error("range/order");
      counts[v-lo]++;previous=v;checked++;
      if(lo+Math.floor(x*(w-1)/N)!==v)mutants.omitInclusiveWidth++;
      if(lo+Math.floor((x*w%N)/N)!==v)mutants.truncateProduct++;
      if(lo+Math.floor(x*w/(N/2))!==v)mutants.wrongShift++;
    }
    if(counts.some(c=>c===0)||Math.max(...counts)-Math.min(...counts)>1)throw Error("coverage/bias");
  }
  const M=1n<<64n, L=-(1n<<63n), H=(1n<<63n)-1n;
  const endpoints=[L,L+1n,-1n,0n,1n,H-1n,H], words=[0n,1n,M/2n-1n,M/2n,M-2n,M-1n];
  let wide=0;
  for(const lo of endpoints)for(const hi of endpoints)if(lo<=hi)for(const x of words){
    const w=hi-lo+1n,v=lo+(x*w>>64n);
    if(v<lo||v>hi||v!==lo+x*w/M)throw Error("wide bounds");
    wide++;
  }
  if(Object.values(mutants).some(x=>x===0))throw Error("mutant survived");
  return {checked,wide,mutants};
}
console.log(JSON.stringify(samplingAudit()));
