# Oráculo de U5 con fracciones exactas. Uso: u5.py BINARIO N SEMILLA
import sys,random,struct,hashlib,subprocess
from fractions import Fraction as Fr
from collections import Counter
B,N,S=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); r=random.Random(S)
FAM=[('n1',1),('n2',2),('n3',3),('s1',3)]
def fp(d): b=d.encode(); return hashlib.sha256(b'KLS-FP\0\1'+(1).to_bytes(8,'big')+len(b).to_bytes(8,'big')+b).digest()
def conteo(docs,rule):
    n=0; c=[Counter() for _ in FAM]
    for d in docs:
        runs=[d.replace(',','')] if rule=='R' else d.split(',') if rule=='B' else [d]
        for x in runs:
            n+=len(x)
            for f,(nm,s) in enumerate(FAM):
                for i in range(len(x)-s+1):
                    w=x[i:i+s]; c[f][w[0]+w[2] if nm=='s1' else w]+=1
    return n,c
PESOS=[0.0,-0.0,1.0,2.0,3.0,0.7,0.3,0.1,1e308,1e300,5e-324,float('nan'),-1.0,float('inf'),1e-9,7.25]
def caso():
    mix=r.random()<.65; k=r.choice([1,1,2,2,3,3,4]); pool=[''.join(r.choice('abcñ, ') for _ in range(r.randint(1,9))) for _ in range(r.choice([3,8,40]))]
    comps=[]; same=r.random()<.75; rule=r.choice('PRB')
    for i in range(k):
        docs=[r.choice(pool) for _ in range(r.choice([0,1,2,5,20,20]))]
        if r.random()<.1: docs=[',']*len(docs)
        comps.append(dict(name=r.choice(['es','en','ca','pt','eu','gl','fr','it']),ver=r.randint(1,2),K=r.choice([1,4,4,8,12]),rule=rule if same else r.choice('PRB'),mask=15 if r.random()<.8 else r.randint(0,15),nofp=r.random()<.12,docs=docs,w=r.choice(PESOS[2:8]+[1e-9,0.0]) if r.random()<.9 else r.choice(PESOS)))
    return dict(mix=mix,may=r.random()<.5,F=r.choice([1,2,3,4,6]),th=(r.choice([1,5,30]),r.choice([.2,.5]),r.choice([.5,.9])),q=[r.choice(['a','ab','abc','ñ ','  ','zz','c']) for _ in range(3)],c=comps)
def linea(t):
    f=lambda x:struct.pack('>d',x).hex()
    o=['mix' if t['mix'] else 'sum',str(int(t['may'])),str(t['F']),str(t['th'][0]),f(t['th'][1]),f(t['th'][2])]
    for c in t['c']: o.append(':'.join([c['name'],str(c['ver']),str(c['K']),c['rule'],str(c['mask']),str(int(c['nofp'])),f(c['w']),'\n'.join(c['docs']).encode().hex()]))
    return ' '.join(o)
def esperado(t):
    cs=t['c']; seen=set()
    for c in cs:
        k=(c['name'],c['ver']); c['ref']=f"{k[0]}@{k[1]}"
        c['n'],c['cnt']=conteo(c['docs'],c['rule']); c['fps']=Counter(map(fp,c['docs']))
        P=Counter(); 
        for d in c['docs']: P[int.from_bytes(fp(d)[:8],'big')%c['K']]+=conteo([d],c['rule'])[0]
        c['parts']=[x for x in P.values() if x]; c['hidden']=c['nofp'] and bool(c['docs'])
    for c in cs:
        if c['ref'] in seen: return 'Repeated'
        seen.add(c['ref'])
    fin=lambda x:x==x and x not in(float('inf'),float('-inf'))
    if t['mix']:
        # precedencia del encargo: el orden del enum; las reglas solo se comparan entre quienes intervienen
        pos=[c for c in cs if c['w']>0]
        ok=all(fin(c['w']) and c['w']>=0 for c in cs)
        if not t['may'] and len({c['rule'] for c in pos})>1: return 'DifferentProcessing'
        if not ok: return 'InvalidWeight'
        if pos:
            tot=sum(Fr(c['w']) for c in pos)
            if any(Fr(c['w'])/tot<Fr(1e-200) for c in pos): return 'InvalidWeight'
        else: return 'NoPositiveWeight'
        if any(c['n']==0 for c in pos): return 'EmptyWithWeight'
        for c in cs: c['nw']=Fr(c['w'])/tot
        act=pos; doc=pos
    else:
        if len({c['rule'] for c in cs})>1: return 'DifferentProcessing'
        tot=sum(c['n'] for c in cs)
        for c in cs: c['nw']=Fr(c['n'],tot) if tot else None
        act=[c for c in cs if c['n']]; doc=cs
    o={}; o['w']=[(c['ref'],c['nw']) for c in sorted(cs,key=lambda c:(c['name'],c['ver']))]
    who=act or cs
    for f,(nm,_) in enumerate(FAM):
        if any(not c['mask']>>f&1 for c in who):
            o[nm]=None; o['l'+nm]=sorted(c['ref'] for c in who if not c['mask']>>f&1); continue
        if not act: o[nm]=('cero',set().union(*[set()])); continue
        R={}; T=Fr(0)
        for c in act:
            T+=c['nw']*Fr(sum(c['cnt'][f].values()),c['n'])
            for p,x in c['cnt'][f].items(): R[p]=R.get(p,0)+c['nw']*Fr(x,c['n'])
        o[nm]=(T,R)
    o['docs']=sum(len(c['docs']) for c in doc)
    conDocs=[c for c in doc if c['docs']]
    o['uni']=len(conDocs[0]['fps']) if len(conDocs)==1 else None if any(c['hidden'] for c in doc) else len(set().union(*[c['fps'].keys() for c in doc]))
    A=sorted(act,key=lambda c:(c['name'],c['ver']))
    ov=[(a['ref'],b['ref'],len(a['fps'].keys()&b['fps'].keys())) for i,a in enumerate(A) for b in A[i+1:] if not a['hidden'] and not b['hidden'] and a['fps'].keys()&b['fps'].keys()]
    unv=[c['ref'] for c in A if c['hidden']] if len(A)>1 else []
    M=[len(c['parts']) for c in A]
    o['unc']='Unavailable' if not M or min(M)<2 or ov else 'Exploratory' if min(M)<6 or unv else 'Available'
    F=t['F']; Ks={c['K'] for c in A}
    o['cv']=bool(A) and F>=2 and all(F<=k for k in Ks) and (len(Ks)==1 or all(k%F==0 for k in Ks))
    s,hw,co=t['th']; W=[]
    for c in A:
        if c['n']<s: W.append(f"S {c['ref']} {c['n']}")
        if c['n'] and Fr(max(c['parts']),c['n'])>=Fr(str(co)): W.append(f"C {c['ref']} {max(c['parts'])} {c['n']}")
        if len(c['docs'])>len(c['fps']): W.append(f"D {c['ref']} {len(c['docs'])} {len(c['fps'])}")
        if t['mix'] and c['n']<s:
            d=c['nw']-Fr(hw)
            if abs(d)<Fr(1,10**12): W.append(('dudoso',f"W {c['ref']} {c['n']}"))
            elif d>0: W.append(f"W {c['ref']} {c['n']}")
    if t['mix'] and len({c['rule'] for c in A})>1: W.append('P')
    W+=[f'O {a} {b} {n}' for a,b,n in ov]+[f'U {x}' for x in unv]; o['warn']=W
    if not t['mix']: o['tot']=(sum(c['n'] for c in cs),)
    return o
def cerca(h,q):
    x=Fr(struct.unpack('>d',bytes.fromhex(h))[0]); return x==q if q==0 else abs(x-q)<=abs(q)*Fr(1,10**14)
def leer(l):
    if not l.startswith('OK '): return l
    return dict(x.split('=',1) for x in l[3:].split('\t'))
T=[caso() for _ in range(N)]
out=subprocess.run([B],input='\n'.join(map(linea,T))+'\n',capture_output=True,text=True); L=out.stdout.split('\n')
if out.returncode: print(out.stderr[-1500:]); print('caso',len(L)-1, linea(T[len(L)-1])[:600])
bad=0; est=Counter()
for t,l in zip(T,L):
    e=esperado(t); g=leer(l); err=[]
    est[e if isinstance(e,str) else 'ok']+=1
    if isinstance(e,str) or isinstance(g,str):
        if e!=g: err.append(('estado',e if isinstance(e,str) else 'ok',g if isinstance(g,str) else 'ok'))
    else:
        gw=[x.split(',') for x in g['w'].split(';')]
        if [x[0] for x in gw]!=[x[0] for x in e['w']] or any((b[1] is None)!=(a[1]=='-') or b[1] is not None and not cerca(a[1],b[1]) for a,b in zip(gw,e['w'])): err.append(('pesos',e['w'],g['w']))
        for nm,_ in FAM:
            if e[nm] is None:
                if g[nm]!='NC '+','.join(e['l'+nm]): err.append((nm,'NC',e['l'+nm],g[nm]))
            elif e[nm][0]=='cero':
                if g[nm]!='Z': err.append((nm,'Z',g[nm]))
            else:
                TT,R=e[nm]; x=g[nm].split(' '); 
                got={bytes.fromhex(p.split(',')[0]).decode():p.split(',')[1:] for p in x[1:]}
                if not cerca(x[0],TT) or got.keys()!=R.keys() or any(not cerca(got[p][0],R[p]) or not cerca(got[p][1],R[p]/TT) for p in R): err.append((nm,TT,R,g[nm]))
        for k in('docs','uni','unc','cv'):
            if str(e[k])!=g[k]: err.append((k,e[k],g[k]))
        w=[x for x in g['warn'].split(';') if x]; q=[]; 
        for x in e['warn']:
            if isinstance(x,tuple):
                if x[1] in w: q.append(x[1])
            else: q.append(x)
        if w!=q: err.append(('avisos',q,w))
        if 'tot' in e and g['tot']!=str(e['tot'][0]): err.append(('tot',e['tot'],g['tot']))
    if err:
        bad+=1
        if bad<=3: print('DIF',err[:2],'\n ',linea(t)[:500])
print('casos',N,'diferencias',bad,dict(est))
