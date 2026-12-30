"""u13d_sitios.py SITIOS CARPETA_TECLADOS [N]: carga por capa y nivel (Q155) frente al recorrido del texto.
La regla sale de docs/ENCARGO-U13D.md, punto 2. SITIOS es el binario de u13d_sitios.rs."""
import sys,json,random,subprocess,tempfile,os
sys.path.insert(0,os.path.dirname(__file__));import u11
class P(str):
    """Una pulsacion que recuerda su sitio (capa, nivel)."""
    def __new__(c,k,s):
        x=str.__new__(c,k);x.s=s;return x
class T2(u11.Teclado):
    def pulsa(s,k,sitio,modo):
        r=super().pulsa(k,sitio,modo)
        return r and ([P(q,(sitio[2] or '',u11.NIV[sitio[1]])) for q in r[0]],r[1],r[2])
ARRIBA={'plain':'shift','altgr':'shift-altgr','shift':'shift','shift-altgr':'shift-altgr'}
def sube(p):return P(str(p),(p.s[0],ARRIBA[p.s[1]]))
def reparte(t,x,modo,caps,ambito):
    """{(capa,nivel):{tecla:n}} siguiendo el texto letra a letra"""
    R={};r=lambda g:R.setdefault(g,t.ruta(g,modo))
    cap=next((k for k in t.fun['caps'] if k in t.dedo),None) if caps else None
    def ss(g):
        q=u11.minus(g);z=q and r(q)
        return z if z and not any(k in t.fun['shift'] for k in z[0]) else None
    out={}
    def pon(p):
        d=out.setdefault(p.s,{});d[str(p)]=d.get(str(p),0)+1
    i=0
    while i<len(x):
        j=i
        if cap:
            while j<len(x) and ss(x[j]):j+=1
        if j-i>=2:
            for g in x[i:j]:
                z=ss(g)[0];fin=z[-1].s
                # la muerta (y lo suyo) se queda; la que escribe, con lo que se mantiene para ella, sube
                nb=cuantas(fin)
                for q in z[:-nb]:pon(q)
                for q in z[-nb:]:pon(sube(q))
            for g in(x[i],x[j-1]):pon(sube(P(cap,ss(g)[0][-1].s)))
            i=j;continue
        g=x[i];i+=1
        if ambito=='alphabetic' and not u11.U.category(g[0]).startswith(('L','Nl')):continue
        z=r(g)
        if z:
            for q in z[0]:pon(q)
    return out
def cuantas(s):
    """las pulsaciones de un sitio: la tecla y lo que se mantiene para ella"""
    return 1+(s[1] in('shift','shift-altgr'))+(s[1] in('altgr','shift-altgr'))+(s[0]!='')
def main():
    E,C=sys.argv[1:3];N=int(sys.argv[3]) if len(sys.argv)>3 else 60
    R=random.Random(155);D=tempfile.mkdtemp();mal=hechos=0
    ALF="aeiosntr  aeiosntr lmñç ÁÁÉÉÍÓÚÑÇ áéíóúü AEIOSNTRMLKXQZ .,;:¿?¡!()12345 \n@#€[]{}|\\ªº<>-_'\"ß漢^~`´¨"
    for f in sorted(os.listdir(C)):
        if not f.endswith('.json'):continue
        doc=json.load(open(f'{C}/{f}'));t=T2(doc);t2=T2(doc,True)
        for _ in range(N):
            m=R.random();n=R.randint(1,90)
            x=''.join(R.choice('aAbBñÑéÉÁ .1' if m<.4 else ALF) for _ in range(n))
            open(D+'/t.txt','w',newline='').write(x)
            o=dict(scope=R.choice(['text','alphabetic']),shift=R.choice(['opposite','left','right']))
            caps=R.random()<.5 and any(k in t.dedo for k in t.fun['caps'])
            r=subprocess.run([E,f'{C}/{f}',D+'/t.txt']+[f'{k}={v}' for k,v in o.items()]+(['caps'] if caps else []),capture_output=True,text=True)
            if r.returncode:print('ERROR',f,repr(x),o,caps,r.stderr[:300]);mal+=1;continue
            z=json.loads(r.stdout)
            for que,tt in(('own',t),('other',t2)):
                if z[que] is None:continue
                e={f'{c}/{ni}':d for (c,ni),d in reparte(tt,x,o['shift'],caps,o['scope']).items()}
                v={k:{a:b for a,b in d.items() if b} for k,d in z[que].items()};v={k:d for k,d in v.items() if d}
                hechos+=1
                if e!=v:
                    mal+=1
                    if mal<12:print(f,que,'oraculo',e,'zka',v,repr(x),o,caps)
    print('textos',hechos,'diferencias',mal);sys.exit(bool(mal))
if __name__=='__main__':main()
