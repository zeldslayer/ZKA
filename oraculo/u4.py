"""Oráculo U4: corpus por líneas -> documentos, particiones, pliegues y conteos por partición. Sin usar el núcleo."""
import sys,random,hashlib; sys.path.insert(0,'/home/claude/oraculo')
from huella import base,fp,part
from collections import Counter
P=list('aaaeeennnbcd ')+['\n','\n','\r\n','\r',',','é','ñ','\ufeff','\u2028']  # sin marcas sueltas: grafema = carácter
random.seed(64)
def lineas(t):
    t=t[1:] if t.startswith('\ufeff') else t
    b=t.replace('\r\n','\n').replace('\r','\n'); L=b.split('\n')
    if L[-1]=='': L.pop()
    return [l for l in L if l],sum(1 for l in L if not l)
def resumen(docs):
    C=[Counter() for _ in range(4)]
    for d in docs:
        for r in d.split(','):               # la coma es Boundary
            for i in range(len(r)):
                C[0][r[i]]+=1
                if i+1<len(r): C[1][r[i:i+2]]+=1
                if i+2<len(r): C[2][r[i:i+3]]+=1; C[3][r[i]+r[i+2]]+=1
    s=';'.join(str(sum(c.values()))+':'+','.join(f"{'.'.join('%x'%ord(x) for x in k)}={v}" for k,v in sorted(c.items(),key=lambda z:[*map(ord,z[0])])) for c in C)
    return f"{len(docs)}/{len({fp([d]) for d in docs})}/{sum(C[0].values())}/{hashlib.sha256(s.encode()).hexdigest()[:16]}"
inn=[];exp=[]
for i in range(1500):
    t=''.join(random.choices(P,k=random.choice([0,1,5,40,200,3000 if i%50==0 else 80]))); K=random.choice([1,2,7,256,1000]); F=random.randint(1,min(K,12))
    D,v=lineas(t); by={}
    for d in D: by.setdefault(part(fp([d]),K),[]).append(d)
    f=[[] for _ in range(F)]
    for k,x in by.items(): f[k%F]+=x
    inn.append(f"{K} {F} {t.encode().hex() or '-'}"); exp.append(' '.join([str(v),resumen(D),'|'.join(f'{k}@{resumen(x)}' for k,x in sorted(by.items())),'|'.join(map(resumen,f))]))
open('/home/claude/oraculo/u4.in','w').write('\n'.join(inn)+'\n'); open('/home/claude/oraculo/u4.exp','w').write('\n'.join(exp)+'\n')
