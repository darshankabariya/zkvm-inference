import sys, json, os, statistics as st
d=sys.argv[1]
blocks={}
for fn in sorted(os.listdir(d)):
    if not fn.endswith('.json'): continue
    j=json.load(open(os.path.join(d,fn)))
    rows=j['rows'] if isinstance(j,dict) else j
    for b in rows:
        blocks[b['block_number']]=b
bn=sorted(blocks)
print('blocks fetched',len(bn),bn[0],'..',bn[-1])
full=[blocks[n] for n in bn if blocks[n].get('gas_used') is not None and blocks[n].get('timestamp')]
print('blocks with gas_used',len(full))
ts=[b['timestamp'] for b in full]
print('block timestamp range',min(ts),'..',max(ts))
gas=[b['gas_used'] for b in full]
tx=[b['transaction_count'] for b in full if b.get('transaction_count') is not None]
q=sorted(gas)
print('gas_used: mean=%.0f median=%.0f min=%d p10=%d p90=%d max=%d'%(st.mean(gas),st.median(gas),q[0],q[int(0.1*(len(q)-1))],q[int(0.9*(len(q)-1))],q[-1]))
if tx: print('tx count: mean=%.1f median=%.1f'%(st.mean(tx),st.median(tx)))
# per cluster
per={}
for b in full:
    for p in b.get('proofs',[]):
        if p.get('proof_status')!='proved' or p.get('proving_time') is None: continue
        c=p['cluster_version']['cluster']
        z=p['cluster_version']['zkvm_version']
        key=c['name']
        per.setdefault(key,{'num_gpus':c['num_gpus'],'hw':c.get('hardware_description'),'zk':z['zkvm']['name']+' '+z['version'],'isa':z['zkvm'].get('isa'),'rows':[]})
        g=p.get('gpu_price_index') or {}
        per[key]['rows'].append((b['block_number'],p['proving_time'],p.get('proving_cycles'),b['gas_used'],float(g['hourly_price']) if g.get('hourly_price') is not None else None))
print()
hdr='cluster|zkvm|isa|gpus|n|mean_ms|median_ms|p90_ms|max_ms|mean_cycles|median_cycles|sum_cycles/sum_s (Mcyc/s cluster)|per-GPU Mcyc/s|median per-proof Mcyc/s cluster|mean gas(blocks proved)|Mgas/s cluster|cycles/gas|mean cost $|median cost $'
print(hdr)
for k,v in sorted(per.items(), key=lambda kv: st.mean([r[1] for r in kv[1]['rows']])):
    rows=v['rows']
    t=[r[1] for r in rows]
    cyc=[(r[2],r[1]) for r in rows if r[2] is not None]
    qs=sorted(t)
    sc=sum(c for c,_ in cyc); stt=sum(tt for _,tt in cyc)/1000.0
    thr=sc/stt/1e6 if cyc else float('nan')
    medthr=st.median([c/(tt/1000.0)/1e6 for c,tt in cyc]) if cyc else float('nan')
    g=[r[3] for r in rows]
    gps=sum(g)/(sum(t)/1000.0)/1e6
    cpg=(sc/sum(r[3] for r in rows if r[2] is not None)) if cyc else float('nan')
    costs=[v['num_gpus']*r[4]*r[1]/3600000.0 for r in rows if r[4] is not None]
    print('%s|%s|%s|%d|%d|%.0f|%.0f|%d|%d|%.4g|%.4g|%.2f|%.2f|%.2f|%.4g|%.2f|%.2f|%.6f|%.6f'%(k,v['zk'],v['isa'],v['num_gpus'],len(rows),st.mean(t),st.median(t),qs[int(0.9*(len(qs)-1))],qs[-1],st.mean([c for c,_ in cyc]) if cyc else float('nan'),st.median([c for c,_ in cyc]) if cyc else float('nan'),thr,thr/v['num_gpus'],medthr,st.mean(g),gps,cpg,st.mean(costs) if costs else float('nan'),st.median(costs) if costs else float('nan')))
# price index
prices=set()
for b in full:
    for p in b.get('proofs',[]):
        g=p.get('gpu_price_index')
        if g: prices.add((g.get('gpu_name'),g.get('hourly_price'),g.get('created_at')))
print('\ngpu price index rows seen:',sorted(prices))
