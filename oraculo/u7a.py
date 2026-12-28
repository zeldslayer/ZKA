# u7a.py BINARIO CASOS SEMILLA: escribe el JSON de intercambio por su cuenta y lo compara byte a byte
import sys,random,subprocess,os,tempfile,shutil,json,hashlib
from collections import Counter
B,N,S=os.path.abspath(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3]); r=random.Random(S); D=tempfile.mkdtemp(prefix='zka ñ ')
def z(p,*a): q=subprocess.run([B,'--project',os.path.join(D,p),*a],capture_output=True); return q.returncode,q.stdout.decode(),q.stderr.decode()
N8=lambda n:n.to_bytes(8,'big'); T=lambda s:N8(len(s.encode()))+s.encode()
FAM={'n1':(0,1,0),'n2':(1,2,0),'n3':(2,3,0),'s1':(3,3,1),'s2':(3,4,2)}
def leb(n):
    o=b''
    while 1:
        b=n&127;n>>=7
        if n:o+=bytes([b|128])
        else:return o+bytes([b])
def fp(d): b=d.encode(); return hashlib.sha256(b'KLS-FP\0\1'+N8(1)+N8(len(b))+b).digest()
PROG=subprocess.run([B,'--version'],capture_output=True,text=True).stdout.split()[-1]
def corpus(nm,ver,docs,K,fams,rules,fing,texto):
    act={g:a for g,a in rules}
    def runs(d):
        o=[[]]
        for c in d:
            a=act.get(c)
            if a=='remove': continue
            if a=='boundary': o.append([]); continue
            o[-1].append(c)
        return [x for x in o if x]
    P={}; seen=Counter()
    for d in docs:
        h=fp(d); k=int.from_bytes(h[:8],'big')%K; p=P.setdefault(k,dict(d=0,h=set(),g=0,f=[Counter() for _ in fams])); p['d']+=1; p['h'].add(h); seen[h]+=1
        for x in runs(d):
            p['g']+=len(x)
            for i,f in enumerate(fams):
                s=FAM[f][1]
                for j in range(len(x)-s+1): p['f'][i][(x[j],x[j+s-1]) if f[0]=='s' else tuple(x[j:j+s])]+=1
    G=GR(P,docs,runs); ix={g:i for i,g in enumerate(G)}
    parts=[]; can=b''
    for k in sorted(P):
        p=P[k]; can+=N8(k)+N8(p['d'])+N8(len(p['h']))+N8(p['g']); fs=[]
        for c in p['f']:
            E=sorted((tuple(ix[g] for g in t),n) for t,n in c.items()); w=sum(c.values()); b=b'';a=0
            for t,n in E:
                b+=leb(t[0]-a)+b''.join(map(leb,t[1:]))+leb(n); a=t[0]
            can+=N8(w)+N8(len(b))+b; fs.append({'windows':str(w),'patterns':[[*t,str(n)] for t,n in E]})
        parts.append({'index':k,'documents':str(p['d']),'unique':str(len(p['h'])),'graphemes':str(p['g']),'families':fs})
    n=len(docs); org=[0,0,n] if texto else [0,n,0]
    enc=[('utf-8',n)] if n else []
    h=T('ZKA-STORE/1')+T('KLS-FP/1')+T('18.0.0')+N8(1)+T(PROG)+N8(K)+b''.join(map(N8,[n,0,0,0,0,0,*org,0]))
    R=sorted(rules,key=lambda x:x[0].encode()); h+=N8(len(R))+b''.join(T(g)+N8({'preserve':0,'remove':1,'boundary':2}[a]) for g,a in R)
    h+=N8(len(fams))+b''.join(N8(FAM[f][0])+N8(FAM[f][2]) for f in fams)
    h+=N8(len(enc))+b''.join(N8(0)+N8(x) for _,x in enc)+N8(0)
    M=sorted(seen.items()) if fing else []; h+=N8(len(M))+b''.join(a+N8(b) for a,b in M)
    h+=N8(len(G))+b''.join(map(T,G))+N8(len(P))+can
    emp=[];
    for k in range(K):
        if k in P: continue
        if emp and emp[-1][1]==k-1: emp[-1][1]=k
        else: emp.append([k,k])
    return {'name':nm,'version':ver,'program':PROG,'partition_count':K,'families':list(fams),'rules':[{'grapheme':g,'action':a} for g,a in R],
     'documents':{'total':str(n),'unique':str(len(seen)),'files':str(org[0]),'lines':str(org[1]),'texts':str(org[2]),'empty_lines':'0'},
     'observations':{'encodings':[{'encoding':e,'documents':str(x)} for e,x in enc],'byte_order_marks':'0','line_endings_changed':'0','composition_changed':'0','repaired_documents':'0','replacements':'0','invisible':[]},
     'fingerprints':[{'sha256':a.hex(),'copies':str(b)} for a,b in M] if fing else None,
     'totals':{'graphemes':str(sum(p['g'] for p in P.values())),'windows':[str(sum(sum(p['f'][i].values()) for p in P.values())) for i in range(len(fams))]},
     'graphemes':G,'partitions':parts,'empty_partitions':emp,'sha256':hashlib.sha256(h).hexdigest()}
def GR(P,docs,runs):
    # diccionario: grafemas procesados (después de las reglas), si hay alguna familia
    return sorted({g for d in docs for x in runs(d) for g in x},key=lambda g:g.encode())
CMP=lambda c,R:hashlib.sha256(T('ZKA-COMPOSITE/1')+N8(1 if c['mode']=='mix' else 0)+N8(int(c['rules_may_differ']))+N8(len(R))+b''.join(a+b for a,b in sorted(R))).hexdigest()
def doc(cs,comp=None): return json.dumps({'format':'ZKA-EXCHANGE','version':1,'program':PROG,'unicode':'18.0.0','fingerprint_scheme':'KLS-FP/1','corpora':cs,'composite':comp,'external':None},ensure_ascii=False,separators=(',',':')).encode()
bad=0
def dif(q,a,b):
    global bad;bad+=1
    if bad<4:
        i=next((i for i,(x,y) in enumerate(zip(a,b)) if x!=y),min(len(a),len(b))); print('DIF',q,i,'\n esp',a[max(0,i-150):i+120],'\n obt',b[max(0,i-150):i+120])
AL='abcñé ,.;"\\<&😀ß'
def alta(p,nm,forz=None):
    docs=[''.join(r.choice(AL) for _ in range(r.randint(1,12))) for _ in range(r.randint(1,25))]; K=r.choice([1,2,7,256,256,65536]); fams=r.choice([['n1','n2','n3','s1'],['n1'],['n2','s2'],['n1','n2','n3','s1','s2']]); rules=[(g,r.choice(['remove','boundary'])) for g in r.sample(',.;<',r.choice([0,0,1,3]))]
    if forz: rules=forz
    t=os.path.join(D,'t.txt'); open(t,'w',encoding='utf-8',newline='').write('\n'.join(docs)+'\n')
    a=[x for g,c in rules for x in('--'+c,g)]; q=z(p,'corpus','import',nm,t,'--lines','--partitions',str(K),'--families','+'.join(fams),*a)
    if q[0]: print('IMPORT',q); sys.exit(1)
    return docs,K,fams,rules
for i in range(N):
    p=f'{i}.zka'; q=f'{i}b.zka'; f=r.random()<.4; x=alta(p,'es'); J=os.path.join(D,f'{i}.json')
    e=doc([corpus('es',1,*x,f,False)]); g=z(p,'profile','export','es',J,*(['--with-fingerprints'] if f else []))
    o=open(J,'rb').read() if g[0]==0 else str(g).encode()
    if o!=e: dif('corpus',e,o)
    # mi archivo, importado por el programa y vuelto a exportar
    J2=os.path.join(D,'mio.json'); open(J2,'wb').write(e); a=z(q,'project','init'); a=z(q,'profile','import',J2); J3=os.path.join(D,f'{i}c.json'); b=z(q,'profile','export','es',J3,*(['--with-fingerprints'] if f else []))
    if a[0] or b[0] or open(J3,'rb').read()!=e: dif('ida y vuelta',e,str((a,b)).encode())
    if i%2==0:
        y=alta(p,'en',x[3] if i%4 else None); mix=i%4==0
        w=[r.choice([1.0,70.0,0.1,1e-9,1/3,2.5e17,5e-100]) for _ in range(2)]
        c=z(p,'compose','mix','m',f'es={w[0]!r}',f'en={w[1]!r}','--allow-different-rules') if mix else z(p,'compose','sum','m','es','en')
        if c[0]: 
            if 'familia' in c[2] or c[0]==4: continue
            dif('compose',b'',str(c).encode()); continue
        K=os.path.join(D,f'{i}m.json'); g=z(p,'profile','export','compose:m',K)
        if g[0]: dif('exp mezcla',b'',str(g).encode()); continue
        d=json.loads(open(K,'rb').read()); C=d['composite']
        if [float(k['weight']) if mix else k['weight'] for k in sorted(C['components'],key=lambda k:k['corpus'])]!=([w[1],w[0]] if mix else [None,None]): dif('pesos',str(w).encode(),str(C).encode())
        ec={'es':corpus('es',1,*x,False,False),'en':corpus('en',1,*y,False,False)}
        if any(c!=ec[c['name']] for c in d['corpora']) or len(d['corpora'])!=2 or C['mode']!=('mix' if mix else 'sum'): dif('componentes',b'',json.dumps(d)[:300].encode())
        import struct
        R=[(bytes.fromhex(ec[k['corpus']]['sha256']),struct.pack('>d',float(k['weight'])) if mix else b'') for k in C['components']]
        if C.get('sha256')!=CMP(C,R): dif('resumen mezcla',CMP(C,R).encode(),str(C).encode())
        z(q+'m','project','init'); a=z(q+'m','profile','import',K); s1=z(p,'stats','show','compose:m','--family',x[2][0],'--plain') ; s2=z(q+'m','stats','show','compose:m','--family',x[2][0],'--plain')
        if a[0] or s1!=s2: dif('mezcla importada',str(s1).encode(),str((a,s2)).encode())
print('casos',N,'diferencias',bad)
# manipulaciones: todo cambio debe rechazarse y no publicar nada
base=json.loads(doc([corpus('es',1,['banana, ñandú','hola'],7,['n1','n2'],[(',','remove')],True,False)])); rech=tot=0; esc=[]
def caminos(o,c=()):
    yield c,o
    if isinstance(o,dict):
        for k,v in o.items(): yield from caminos(v,c+(k,))
    elif isinstance(o,list):
        for k,v in enumerate(o): yield from caminos(v,c+(k,))
def pon(c,f):
    d=json.loads(json.dumps(base)); o=d
    for k in c[:-1]: o=o[k]
    f(o,c[-1]); return d
mut=[]
for c,v in caminos(base):
    if not c: continue
    def bor(o,k): del o[k]
    mut.append((c,'borrar',pon(c,bor)))
    if isinstance(v,str):
        for w in([str(int(v)+1),'0'+v,'+'+v,' '+v,str(2**64)] if v.isdigit() else [v+'x','']): mut.append((c,w,pon(c,lambda o,k,w=w:o.__setitem__(k,w))))
        if v.isdigit(): mut.append((c,'num',pon(c,lambda o,k:o.__setitem__(k,int(v)))))
    elif isinstance(v,int) and not isinstance(v,bool):
        for w in(v+1,-1,1.5,2**40,str(v)): mut.append((c,w,pon(c,lambda o,k,w=w:o.__setitem__(k,w))))
    elif isinstance(v,dict): mut.append((c,'extra',pon(c,lambda o,k:o[k].__setitem__('zz',1))))
    elif isinstance(v,list):
        if len(v)>1 and v!=v[::-1]: mut.append((c,'invertir',pon(c,lambda o,k:o[k].reverse())))
        if v: mut.append((c,'repetir',pon(c,lambda o,k:o[k].append(o[k][-1]))))
ok={('corpora',0,'name'),('corpora',0,'version'),('program',)}
for n,(c,w,d) in enumerate(mut):
    p=f'm{n}.zka'; J=os.path.join(D,'m.json'); open(J,'w',encoding='utf-8').write(json.dumps(d,ensure_ascii=False)); z(p,'project','init'); a=z(p,'profile','import',J); l=z(p,'corpus','list'); tot+=1
    if a[0]==0 and not(c in ok): esc.append((c,w))
    elif a[0] and 'es ' in l[1]: esc.append((c,w,'publicó'))
    elif a[0] not in(0,4,5): esc.append((c,w,a))
print('manipulaciones',tot,'aceptadas indebidamente',len(esc),esc[:8]); shutil.rmtree(D)
