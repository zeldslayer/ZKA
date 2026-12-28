import sqlite3,hashlib,sys,collections,unicodedata
sys.path.insert(0,'/home/claude/oraculo')
from bloque import bloque
db,txt=sys.argv[1:3]
c=sqlite3.connect(f'file:{db}?mode=ro',uri=True); q=lambda s,*a:c.execute(s,a).fetchall()
N=lambda n:n.to_bytes(8,'big'); I=lambda b:int.from_bytes(b,'big'); T=lambda s:N(len(s.encode()))+s.encode()
v=q('select * from version order by id')[-1]; vid=v[0]; scheme,uni,codec,prog,K=v[3:8]
cols=[r[1] for r in q('pragma table_info(version)')]; V=dict(zip(cols,v))
h=b'';h+=T('ZKA-STORE/1')+T(scheme)+T(uni)+N(codec)+T(prog)+N(K)
for x in 'documents byte_order_marks line_endings_changed composition_changed repaired_documents replacements files lines texts empty_lines'.split(): h+=V[x]
R=q('select grapheme,action from rule where version=?',vid); R.sort(key=lambda r:r[0].encode()); h+=N(len(R))+b''.join(T(g)+N(a) for g,a in R)
F=q('select kind,between_graphemes from family where version=? order by position',vid); h+=N(len(F))+b''.join(N(k)+b for k,b in F)
for t,a,b in(('encoding','encoding','documents'),('invisible','character','occurrences')):
    r=q(f'select {a},{b} from {t} where version=? order by 1',vid); h+=N(len(r))+b''.join(N(x)+y for x,y in r)
M=q('select fingerprint,copies from manifest where version=? order by 1',vid); h+=N(len(M))+b''.join(a+b for a,b in M)
G=[g for _,g in q('select id,grapheme from grapheme where version=? order by id',vid)]; h+=N(len(G))+b''.join(map(T,G))
P=q('select partition,documents,unique_documents,graphemes from part where version=? order by 1',vid); h+=N(len(P))
got={}
for p,d,u,g in P:
    h+=N(p)+d+u+g; got[p]=[I(d),I(u),I(g)]
    for f,w,e in q('select family,windows,entries from block where version=? and partition=? order by family',vid,p):
        h+=w+N(len(e))+e; n={0:1,1:2,2:3,3:2}[F[f][0]]; t,b=bloque(e,n,len(G)); assert t==I(w)
        got[p].append({tuple(G[i] for i in k):x for k,x in b.items()})
print('resumen',hashlib.sha256(h).digest()==V['digest'],'K',K,'particiones',len(P))
# recuento desde cero (texto latino sin grafemas compuestos tras NFC)
exp={};seen=set()
for l in open(txt,encoding='utf-8',newline=''):
    l=unicodedata.normalize('NFC',l.rstrip('\r\n'))
    if not l: continue
    assert not any(unicodedata.combining(x) or ord(x)>0x2fff for x in l)
    b=l.encode(); fp=hashlib.sha256(b'KLS-FP'+b'\0\1'+N(1)+N(len(b))+b).digest(); k=int.from_bytes(fp[:8],'big')%K
    e=exp.setdefault(k,[0,0,0]+[collections.Counter() for _ in F]); e[0]+=1; e[1]+=fp not in seen; seen.add(fp); e[2]+=len(l)
    for j,(kind,b8) in enumerate(F):
        s={0:1,1:2,2:3,3:I(b8)+2}[kind]
        for i in range(len(l)-s+1):
            w=l[i:i+s]; e[3+j][tuple(w) if kind<3 else (w[0],w[-1])]+=1
print('contenido igual',exp==got, 'documentos',sum(e[0] for e in exp.values()),'grafemas',sum(e[2] for e in exp.values()), 'familias',len(F))
