import sys,json,math,itertools,collections
sys.path.insert(0,'/home/claude/oraculo');import u11,u14a
con=lambda d,p:[k.pop('shared_thumb',0) and d['fingering']['fingers'].__setitem__(k['id'],p) for k in d['geometry']['keys']] and d
x=open('es.txt').read()
V={'DH 1/1,1/1,3/1,6':dict(I=1,M=1.1,R=1.3,P=1.6,T=1),'suave 1/1/1,1/1,2':dict(I=1,M=1,R=1.1,P=1.2,T=1),'velocidad':dict(I=1,M=1,R=1.15,P=1.2,T=1),'fuerza 1/1/1,4/2,8':dict(I=1,M=1,R=1.4,P=2.8,T=1),'iguales':dict(I=1,M=1,R=1,P=1,T=1)}
F={'lineal':lambda a,l:1+a+2*l,'recta':lambda a,l:1+math.hypot(a,2*l),'log':lambda a,l:1+math.log2(1+math.hypot(a,2*l))}
FI={'mismo':(2.5,3,4),'PR':(.5,1,1.5),'RM':(.1,.2,.3)}
def datos(f):
    R=[]
    for p in('LT','RT'):
        d=json.load(open(f));
        for k in d['geometry']['keys']:
            if k.pop('shared_thumb',0):d['fingering']['fingers'][k['id']]=p
        d['fingering']['rest'].setdefault('LT','A03')
        m=u14a.Medidor(d);T,G=m.trozos(x);t=collections.Counter(q for z in T for q in z);b=collections.Counter(w for z in T for w in zip(z,z[1:]));R.append((m,t,b,G))
    return R
def esf(R,v,fo,par=True):
    s=0
    for m,t,b,G in R:
        e=0
        for q,n in t.items():
            f=m.d[q];X,Y=m.desde(q);e+=n*v[f[1]]*fo(abs(Y),abs(X))
        if par:
            for(p,q),n in b.items():
                f,g=m.d[p],m.d[q]
                if p==q or f[0]!=g[0]:continue
                (xf,yf),(xg,yg)=m.desde(p),m.desde(q);r=min(2,int(abs(yf-yg)+.25+1e-9)) ;c=0
                s2=''.join(sorted(f[1]+g[1]))
                if f==g:c=FI['mismo'][r]
                elif s2=='PR':c=FI['PR'][r]
                elif s2=='MR':c=FI['RM'][r]
                if f!=g and 'T' not in s2 and abs(u14a.RG[f[1]]-u14a.RG[g[1]])==1:
                    sep=(xf-xg) if u14a.RG[f[1]]<u14a.RG[g[1]] else (xg-xf)
                    if sep>=1-1e-9:c+=1
                e+=n*c
        s+=e/G/2
    return s
import glob
for pre in('iso','corne'):
    D={f[len(pre)+1:-5]:datos(f) for f in sorted(glob.glob(pre+'-*.json'))};print(pre,'cobertura',{k:round(r[0][3]/len(x),3) for k,r in D.items()})
    for fn,fo in F.items():
        for vn,v in V.items():
            z={k:esf(r,v,fo) for k,r in D.items()};print(f'{fn:7}{vn:20}',' > '.join(f'{k} {a:.2f}' for k,a in sorted(z.items(),key=lambda w:w[1])))
m=u14a.Medidor(json.load(open('iso-spanish.json')))
ids={}
for q,l in json.load(open('iso-spanish.json'))['letters'].items():
    g=l.get('plain',{});ids[g.get('text')]=q
for fn,fo in F.items():
    print(fn,{c:round(V['DH 1/1,1/1,3/1,6'][m.d[ids[c]][1]]*fo(abs(m.desde(ids[c])[1]),abs(m.desde(ids[c])[0])),2) for c in 'fageqpbzxcn1'})
