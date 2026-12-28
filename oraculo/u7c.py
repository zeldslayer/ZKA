# u7c.py BINARIO CASOS SEMILLA: tablas externas al azar, válidas y no válidas
import sys,random,subprocess,os,tempfile,shutil,unicodedata,json
from fractions import Fraction as Fr
from collections import Counter
B,N,S=os.path.abspath(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3]); r=random.Random(S); D=tempfile.mkdtemp(prefix='zka ñ ')
def z(p,*a): q=subprocess.run([B,'--project',os.path.join(D,p),*a],capture_output=True); return q.returncode,q.stdout.decode(),q.stderr.decode()
esc=lambda g:''.join('\\u{%x}'%ord(c) if c in '\\ \t' else c for c in g)
def red(q,d):
    if q==0: return '0'
    s='-' if q<0 else ''; q=abs(q); n=round(q*10**d); f=lambda n:str(n) if d==0 else f'{n//10**d}.{n%10**d:0{d}d}'
    return s+('<'+f(1) if n==0 else f(n))
bad=0; est=Counter()
def dif(*a):
    global bad;bad+=1
    if bad<6: print('DIF',*[str(x)[:700] for x in a],sep='\n   ')
AL=['a','b','c','ñ','é','e\u0301','E',' ','"',',',';','.','=','1','😀','\\','«']
z('p.zka','project','init'); T={}
for i in range(N):
    n=r.choice([1,1,2,2,3]); fam={1:'n1',2:r.choice(['n2','s1']),3:'n3'}[n]; k=r.randint(1,25)
    pats=[]; seen=set()
    dup=r.random()<.08
    while len(pats)<k and len(seen)<len(AL)**n-3:
        p=tuple(r.choice(AL) for _ in range(n)); q=tuple(unicodedata.normalize('NFC',x) for x in p)
        if q in seen and not dup: continue
        rep=q in seen; seen.add(q); pats.append((p,q))
        if rep: break
    hay_dup=len(seen)<len(pats); counts=r.random()<.5; comp=r.random()<.3; tot=None
    if counts:
        vals=[r.choice([0,1,3,r.randint(0,10**6),10**18]) for _ in pats]; V=[Fr(v) for v in vals]; suma=sum(vals); txt=[str(v) for v in vals]
        if r.random()<.45: tot=r.choice([suma,suma+r.randint(1,1000),max(0,suma-1),2**64-1])
    else:
        d=r.choice([0,1,2,5,18]); w=[r.random() for _ in pats]; esc_=r.choice([1,.6,1.0]); s=sum(w); ent=[int(x/s*esc_*100*10**6)*10**12//10**(18-d) if d<18 else int(x/s*esc_*100*10**6)*10**12 for x in w]
        if r.random()<.3: ent=[round(x/s*100*10**6)*10**12//10**(18-d) + r.choice([0,1]) for x in w]
        if r.random()<.07: ent[0]+=101*10**d
        V=[Fr(e,10**d) for e in ent]; txt=[f'{e//10**d}'+(f'.{e%10**d:0{d}d}' if d else '') for e in ent]; suma=sum(V)
    ext=r.choice(['csv','tsv','sc']); sep={'csv':',','tsv':'\t','sc':';'}[ext]; coma=ext!='csv' and not counts and r.random()<.6
    head=r.random()<.5; conhead=head and r.random()<.7; col='count' if counts else 'share_percent'
    def campo(p):
        s=''.join(p)
        g=[unicodedata.normalize('NFC',x) for x in p]
        m=r.random()
        if m<.25: s='«'+' '.join(esc(x) for x in g)+'»'
        elif m<.4: s=' '.join('U+%04X'%ord(c) for x in p for c in x)
        if any(c in s for c in '"\r\n'+sep) or r.random()<.1: s='"'+s.replace('"','""')+'"'
        return s
    # un literal que parezca otra notación es ambiguo: se evita
    L=[]
    if head: L.append(sep.join(['pattern',col] if conhead else ['letra','valor']))
    for (p,q),t in zip(pats,txt):
        t=t.replace('.',',') if coma else t
        if not counts and r.random()<.1 : t+='%'
        L.append(campo(p)+sep+t)
    f=os.path.join(D,f'{i}.'+('tsv' if ext=='tsv' else 'csv')); open(f,'w',encoding='utf-8',newline='').write(r.choice(['\n','\r\n']).join(L)+r.choice(['','\n']))
    a=['stats','import',f't{i}',f,'--family',fam]+([] if conhead and r.random()<.5 else ['--values','counts' if counts else 'percent'])+(['--total',str(tot)] if tot is not None else [])+(['--complete'] if comp else [])
    err=None
    if hay_dup: err='dup'
    elif counts:
        if suma>=2**64: err='desborda'
        elif tot is not None and tot<suma: err='total'
        elif comp and tot is not None and tot!=suma: err='completa'
    else:
        dd=[len(t.split('.')[1]) if '.' in t else 0 for t in txt]
        if any(v>100 for v in V): err='>100'
        elif suma>100+sum(Fr(1,2*10**x) for x in dd): err='suma'
    g=z('p.zka',*a); est[err or 'ok']+=1
    if (g[0]!=0)!=(err is not None) or (err and g[0]!=4): dif('import',err,a,open(f,encoding='utf-8').read(),g); continue
    if err: continue
    den=(Fr(tot) if tot is not None else Fr(suma)) if counts else Fr(100); Q={q:v for (p,q),v in zip(pats,V)}
    T[f't{i}']=(fam,Q,den,comp,counts,tot)
    d=r.choice([0,2,8]); g=z('p.zka','stats','show',f'external:t{i}','--family',fam,'--plain','--limit','0','--decimals',str(d)); got=[l.split('\t') for l in g[1].split('\n')[1:-1]]
    if den==0: est['den0']+=1; continue
    rows=sorted(sorted(Q,key=lambda q:[x.encode() for x in q]),key=lambda q:-Q[q])
    e=[[fam,' '.join(map(esc,q)),str(Q[q]) if counts else '',red(Q[q]/den*100,d),red(Q[q]/den*100,d) if fam=='n1' else ''] for q in rows]
    if [[*x[:3],x[4],x[5]] for x in got]!=e: dif('show',a,e,g)
    # ausente
    aus=next(''.join(x) for x in [('z',)*n]); g=z('p.zka','stats','show',f'external:t{i}','--family',fam,'--plain','--pattern',aus); x=g[1].split('\n')[1].split('\t') if g[0]==0 and g[1].count('\n')>1 else None
    if comp and (not x or x[4]!='0') or not comp and (x and x[4]!=''): dif('ausente',comp,g)
K=list(T)
for _ in range(N):
    a=r.choice(K); c=[k for k in K if T[k][0]==T[a][0]]; b=r.choice(c); fam,A,da,ca,_,_=T[a]; _,Q,db,cb,_,_=T[b]
    if not da or not db: continue
    d=r.choice([0,2,8]); g=z('p.zka','stats','compare',f'external:{a}',f'external:{b}','--family',fam,'--plain','--limit','0','--decimals',str(d)); got=sorted(l.split('\t') for l in g[1].split('\n')[1:-1])
    v=lambda X,dx,cx,p:X[p]/dx if p in X else (Fr(0) if cx else None); e=[]
    for p in set(A)|set(Q):
        x,y=v(A,da,ca,p),v(Q,db,cb,p); t=y-x if x is not None and y is not None else None
        e.append([fam,' '.join(map(esc,p)),red(x*100,d) if x is not None else '',red(y*100,d) if y is not None else '',('+' if t and t>0 else '')+red(t*100,d) if t is not None else ''])
    if got!=sorted(e): dif('compare',(a,b),sorted(e),got or g)
for k in r.sample(K,min(15,len(K))):
    J=os.path.join(D,k+'.json'); a=z('p.zka','profile','export','external:'+k,J); z(k+'.zka','project','init'); b=z(k+'.zka','profile','import',J); f=T[k][0]; s=[z(p,'stats','show','external:'+k,'--family',f,'--plain') for p in('p.zka',k+'.zka')]
    if a[0] or b[0] or s[0]!=s[1]: dif('json',a,b,s)
print('tablas',N,dict(est),'diferencias',bad,'verify',z('p.zka','project','verify')[0]); shutil.rmtree(D)
