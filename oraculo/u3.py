"""Oráculo de U3: genera corpus difíciles y el resultado esperado, sin usar el núcleo."""
import random,sys,json,codecs,unicodedata as u
sys.path.insert(0,'/home/claude/oraculo'); from huella import base,fp,part
P=['a','e','n',' ',',',';','\n','\r','\r\n','é','\u0301','\u0323','\u0327','\u0308','\ufeff','\u212b','\0','ñ','\u1100','\u1161','\u11a8','👩','\u200d','\u0344','\u1fef','日','\u2126','x','𝅗𝅥']
random.seed(63)
def caso():
    docs=[]
    for _ in range(random.randint(0,5)):
        t=''.join(random.choices(P,k=random.choice([0,1,3,12,60])))
        if docs and random.random()<.3: t=random.choice(docs)[0]
        docs.append((t,random.choice(['utf-8','utf-8-sig','utf-16-le','utf-16-be'])))
    return docs
out=[]
for _ in range(3000):
    d=caso(); L=[]; m={}; le=co=bom=0; enc={}
    for t,e in d:
        b={'utf-8':b'','utf-8-sig':codecs.BOM_UTF8,'utf-16-le':codecs.BOM_UTF16_LE,'utf-16-be':codecs.BOM_UTF16_BE}[e]+t.encode('utf-8' if e.startswith('utf-8') else e)
        s=t; marca=e!='utf-8'
        if not marca and s.startswith('\ufeff'): s=s[1:]; marca=True
        amb=e=='utf-16-le' and s.startswith('\0')
        if amb: s='x'+s; b=codecs.BOM_UTF16_LE+s.encode(e)
        L.append(b.hex()); h=fp([s]).hex(); m[h]=m.get(h,0)+1
        lf=s.replace('\r\n','\n').replace('\r','\n'); le+='\r' in s; co+=u.normalize('NFC',lf)!=lf; bom+=marca
        k={'utf-8':'UTF-8','utf-8-sig':'UTF-8','utf-16-le':'UTF-16 LE','utf-16-be':'UTF-16 BE'}[e]; enc[k]=enc.get(k,0)+1
    out.append((L,f"{len(d)} {len(m)} {bom} {le} {co} "+','.join(f'{k}={v}' for k,v in sorted(enc.items()))+' '+','.join(f'{h}:{c}:{part(bytes.fromhex(h),256)}' for h,c in sorted(m.items()))))
open('/home/claude/oraculo/u3.in','w').write('\n'.join(' '.join(x or '-' for x in a) for a,_ in out)+'\n'); open('/home/claude/oraculo/u3.exp','w').write('\n'.join(b for _,b in out)+'\n')
