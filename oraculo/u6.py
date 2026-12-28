# Oráculo del programa zka: u6.py BINARIO CASOS SEMILLA
import sys,random,subprocess,os,tempfile,shutil,unicodedata
from fractions import Fraction as Fr
from collections import Counter
B,N,S=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); r=random.Random(S); D=tempfile.mkdtemp(prefix='zka ñ '); P=os.path.join(D,'p.zka')
def z(*a): 
    q=subprocess.run([B,'--project',P,*a],capture_output=True); return q.returncode,q.stdout.decode(),q.stderr.decode()
FAM={'n1':1,'n2':2,'n3':3,'s1':3,'s2':4}
AL='abcñé \\\u00a0\t😀U+"-=@'
def esc(g): return ''.join('\\u{%x}'%ord(c) if c in '\\ \u00a0\t' else c for c in g)
def red(q,d):   # q en tanto por ciento, exacto; empate al par
    if q==0: return '0'
    s='-' if q<0 else ''; q=abs(q); n=round(q*10**d)
    f=lambda n:str(n) if d==0 else f'{n//10**d}.{n%10**d:0{d}d}'
    return s+('<'+f(1) if n==0 else f(n))
def cnt(docs,f):
    c=Counter(); s=FAM[f]
    for x in docs:
        for i in range(len(x)-s+1): c[(x[i],x[i+s-1]) if f[0]=='s' else tuple(x[i:i+s])]+=1
    return c
bad=0;tot=0;err=Counter()
def dif(cmd,e,g):
    global bad; bad+=1
    if bad<4: print('DIF',cmd,'\n esperado',e[:500],'\n obtenido',g[:500])
T={}
for k in range(N):
    nm=f'c{k}'; docs=[''.join(r.choice(AL) for _ in range(r.randint(0,14))) for _ in range(r.randint(1,30))]
    fs=[]
    for i,d in enumerate(docs):
        p=os.path.join(D,f'{k} {i}.txt'); open(p,'w',encoding='utf-8',newline='').write(d); fs.append(p)
    a=z('corpus','import',nm,*fs,'--families','n1,n2,n3,s1,s2')
    if a[0]: dif('import',repr(docs),str(a)); continue
    T[nm]=(docs,sum(map(len,docs)))
def tasas(t,f):
    """(conteos|None, share, por100, ventanas)"""
    if t in T:
        d,n=T[t]; c=cnt(d,f); w=sum(c.values()); return c,{p:Fr(x,w) for p,x in c.items()},{p:Fr(x,n) for p,x in c.items()},w
    a,b,wa,wb=M[t]; A,Bb=tasas(a,f),tasas(b,f); s=wa+wb; R=Counter()
    for X,w in((A,wa),(Bb,wb)):
        for p,x in X[2].items(): R[p]+=Fr(w)/s*x
    tt=sum(R.values()); return None,{p:x/tt for p,x in R.items()},R,None
M={}
ok=[t for t in T if T[t][1]]
for k in range(N//3):
    a,b=r.sample(ok,2); wa,wb=r.choice([(1,1),(70,30),(2,5)]); 
    q=z('compose','mix',f'm{k}',f'{a}={wa}',f'{b}={wb}')
    if q[0]: dif('mix','0',str(q)); continue
    M[f'm{k}']=(a,b,wa,wb)
casi=lambda x,d:abs((abs(x)*10**d)%1-Fr(1,2))<Fr(1,10**9) or abs(x)*10**d<0  # frontera de redondeo en mezclas
for _ in range(N*12):
    t=r.choice(list(T)+list(M)); f=r.choice(list(FAM)); d=r.choice([0,1,2,8,8]); o=['--family',f,'--decimals',str(d),'--plain','--limit','0']
    obj=t if t in T else 'compose:'+t; c,s,g,w=tasas(t,f); rows=list(s); orden=lambda p:tuple(x.encode() for x in p)
    m=r.random(); 
    if m<.25: x=r.choice(AL); o+=['--contains',x if r.random()<.5 else 'U+%04X'%ord(x)]; rows=[p for p in rows if x in p]
    elif m<.4: o+=['--invisible']; rows=[p for p in rows if any(x in'\u00a0' for x in p)]; inv=True
    elif m<.55 and s:
        p=r.choice(list(s)); o+=['--pattern',''.join(p) if r.random()<.5 else ' '.join('U+%04X'%ord(x) for x in p)]; rows=[p]
        if o[-1].startswith('-'): o[-2:]=['--pattern='+o[-1]]
    if o[-1].startswith('-') and o[-2]=='--contains': o[-2:]=['--contains='+o[-1]]
    asc=r.random()<.3; rows.sort(key=orden)
    if r.random()<.25: o+=['--sort','pattern']; rows=rows  # ascendente o descendente según el programa; se comprueba aparte
    else: rows.sort(key=lambda p:s[p] if asc else -s[p])
    if asc: o+=['--ascending']
    if '--sort' in o: 
        q=z('stats','show',obj,*o); L=q[1].split('\n')[1:-1]; rows=sorted(rows,key=orden); 
        got=[l.split('\t')[1] for l in L]; e=[' '.join(map(esc,p)) for p in rows]
        tot+=1
        if got!=e and got!=e[::-1] or q[0]: dif(('sort',obj,o),str(e),str(q))
        continue
    lim=r.random()<.3
    if lim: off,n=r.randint(0,5),r.randint(1,6); o[o.index('--limit')+1]=str(n); o+=['--offset',str(off)]; rows=rows[off:off+n]
    q=z('stats','show',obj,*o); tot+=1; L=[l.split('\t') for l in q[1].split('\n')[1:-1]]
    e=[[f,' '.join(map(esc,p)),str(c[p]) if c else '',str(w) if c else '',red(s[p]*100,d),red(g[p]*100,d)] for p in rows]
    if q[0] or not q[1].startswith('family\tpattern\tcount\twindows\tshare_percent\tper_100_graphemes\n'): dif((obj,o),'',str(q)); continue
    if c: 
        if L!=e: dif((obj,o),str(e),str(L))
    else:
        # empates y fronteras: f64
        if [x[:4]+[None] for x in sorted(L)]!=[x[:4]+[None] for x in sorted(e)] and not lim: dif((obj,o),str(e),str(L)); continue
        V={x[1]:x for x in e}
        for x in L:
            y=V.get(x[1]); 
            if y and x!=y:
                p=[p for p in rows if ' '.join(map(esc,p))==x[1]][0]
                if not(casi(s[p]*100,d) or casi(g[p]*100,d)): dif((obj,o),str(y),str(x))
for _ in range(N*4):
    a,b=r.choice(list(T)),r.choice(list(T)); f=r.choice(list(FAM)); d=r.choice([0,2,8]); A,Bb=tasas(a,f),tasas(b,f); tot+=1
    q=z('stats','compare',a,b,'--family',f,'--decimals',str(d),'--plain','--limit','0'); L=[l.split('\t') for l in q[1].split('\n')[1:-1]]
    ks=set(A[1])|set(Bb[1]); df=lambda p:Bb[1].get(p,Fr(0))-A[1].get(p,Fr(0)); ks=sorted(sorted(ks,key=lambda p:tuple(x.encode() for x in p)),key=lambda p:-abs(df(p)))
    if not A[3] or not Bb[3]:
        e=sorted([f,' '.join(map(esc,p)),red(A[1].get(p,Fr(0))*100,d) if A[3] else '',red(Bb[1].get(p,Fr(0))*100,d) if Bb[3] else '',''] for p in ks); L=sorted(L)
    else: e=[[f,' '.join(map(esc,p)),red(A[1].get(p,Fr(0))*100,d),red(Bb[1].get(p,Fr(0))*100,d),('+' if df(p)>0 else '')+red(df(p)*100,d)] for p in ks]
    if q[0] or L!=e: dif((a,b,f,d),str(e),str(q if q[0] else L))
print('corpus',len(T),'mezclas',len(M),'consultas',tot,'diferencias',bad); shutil.rmtree(D)
