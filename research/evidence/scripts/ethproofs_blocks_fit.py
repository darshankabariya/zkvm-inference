import sys, json, os, statistics as st
d=sys.argv[1]
blocks={}
for fn in sorted(os.listdir(d)):
    if not fn.endswith('.json'): continue
    j=json.load(open(os.path.join(d,fn)))
    for b in j['rows']:
        blocks[b['block_number']]=b
per={}
for n,b in blocks.items():
    if b.get('gas_used') is None: continue
    for p in b.get('proofs',[]):
        if p.get('proof_status')!='proved' or p.get('proving_time') is None or p.get('proving_cycles') is None: continue
        c=p['cluster_version']['cluster']
        per.setdefault(c['name'],{'g':c['num_gpus'],'rows':[]})['rows'].append((n,p['proving_cycles'],p['proving_time'],b['gas_used']))
for k,v in sorted(per.items()):
    rows=v['rows']
    x=[r[1]/1e6 for r in rows]; y=[r[2]/1000.0 for r in rows]
    mx=st.mean(x); my=st.mean(y)
    sxx=sum((a-mx)**2 for a in x); sxy=sum((a-mx)*(b-my) for a,b in zip(x,y))
    slope=sxy/sxx; icpt=my-slope*mx
    syy=sum((b-my)**2 for b in y)
    r2=sxy*sxy/(sxx*syy)
    last=[r[0]%10 for r in rows]
    from collections import Counter
    cnt=Counter(last)
    print('%-40s gpus=%d n=%d  fit: t_s = %.3f + %.5f * Mcycles  (R2=%.3f) => marginal %.1f Mcyc/s cluster, %.1f Mcyc/s per GPU | block%%10 dist: %s'%(k,v['g'],len(rows),icpt,slope,r2,1/slope,1/slope/v['g'],dict(sorted(cnt.items()))))
    # largest block
    big=max(rows,key=lambda r:r[1])
    print('      largest: block %d cycles=%d time_ms=%d gas=%d -> %.1f Mcyc/s cluster'%(big[0],big[1],big[2],big[3],big[1]/(big[2]/1000.0)/1e6))
