"""u14a.py [MEDIDAS TECLADOS [N]]: recorrido, LSB, tijeras y filas siguiendo el texto pulsacion a pulsacion.
La regla sale de docs/norma/METRICS.md 4 y docs/ENCARGO-U14A.md. MEDIDAS es el binario de u14a_medidas.rs.
Mueve los dedos de verdad: cada dedo esta en su reposo o en su ultima tecla si acaba de pulsar."""
import sys,os,json,math,random,subprocess,tempfile
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import u11
RG={'P':0,'R':1,'M':2,'I':3,'T':4}
class Medidor:
    def __init__(s,doc,otro=False):
        s.t=u11.Teclado(doc,True) if otro else u11.Teclado(doc)
        g=doc['geometry'];s.g=g['hands'];s.k={k['id']:(k['x'],k['y']) for k in g['keys']}
        s.rest=doc['fingering']['rest'];s.d=s.t.dedo
    def loc(s,q,m):
        a=math.radians(s.g['left' if m=='L' else 'right']);x,y=s.k[q]
        X=math.cos(a)*x+math.sin(a)*y;Y=math.cos(a)*y-math.sin(a)*x
        return(-X if m=='L' else X),Y
    def desde(s,q):
        f=s.d[q];a,b=s.loc(q,f[0]),s.loc(s.rest[f],f[0]);return a[0]-b[0],a[1]-b[1]
    def mide(s,trozos,lsb=1.0):
        """trozos: listas de pulsaciones seguidas, con un corte entre cada dos"""
        dist=lambda a,b:math.dist(s.k[a],s.k[b])
        R={f:0.0 for f in('LP','LR','LM','LI','LT','RP','RR','RM','RI','RT')};A=B=0;alc=0.0
        n=dict(lsb=0,una=0,dos=0,una_larga=0,dos_larga=0);filas=[0]*6;pares={}
        usados={s.d[q] for t in trozos for q in t}
        faltan=sorted(f for f in usados if f not in s.rest)
        if faltan:return{'faltan':faltan}
        for t in trozos:
            ant=None
            for q in t:
                f=s.d[q];h=s.rest[f];A+=1;alc+=dist(q,h)
                if ant is not None and s.d[ant]==f:R[f]+=dist(ant,q)       # sigue desde donde esta
                else:R[f]+=dist(h,q)                                       # sale del reposo
                if ant is not None and s.d[ant]!=f:R[s.d[ant]]+=dist(ant,s.rest[s.d[ant]]) # el otro vuelve
                x,y=s.desde(q)
                if f[1]=='T':filas[5]+=1
                else:
                    r=math.floor(abs(y)+.5+1e-9)*(1 if y>0 else -1);filas[max(-2,min(2,r))+2]+=1
                if ant is not None:
                    B+=1;a=s.d[ant]
                    if a[0]==f[0] and 'T' not in(a[1],f[1]) and abs(RG[a[1]]-RG[f[1]])==1:
                        (xa,ya),(xf,yf)=s.desde(ant),s.desde(q)
                        sep=(xa-xf) if RG[a[1]]<RG[f[1]] else (xf-xa);dy=ya-yf;cl=[]
                        if sep>=lsb-1e-9:cl.append('lsb')
                        k='dos' if abs(dy)>=1.75-1e-9 else 'una' if abs(dy)>=.75-1e-9 else None
                        if k:
                            cl.append(k);bajo=a if dy>0 else f
                            if bajo[1] in 'MR':cl.append(k+'_larga')
                        for c in cl:
                            n[c]+=1
                            if c in('lsb','dos'):p=pares.setdefault(c,{});p[ant,q]=p.get((ant,q),0)+1
                ant=q
            if ant is not None:R[s.d[ant]]+=dist(ant,s.rest[s.d[ant]])
        return dict(total=sum(R.values()),sin=sum(v for f,v in R.items() if f[1]!='T'),dedo=R,alcance=alc,A=A,B=B,**n,filas=filas,pares=pares)
    def trozos(s,x,modo='opposite',caps=False,ambito='text'):
        t=s.t;R={};r=lambda g:R.setdefault(g,t.ruta(g,modo));T=[[]];G=0
        cap=next((k for k in t.fun['caps'] if k in t.dedo),None) if caps else None
        def ss(g):
            q=u11.minus(g);z=q and r(q)
            return z if z and not any(k in t.fun['shift'] for k in z[0]) else None
        i=0
        while i<len(x):
            j=i
            if cap:
                while j<len(x) and ss(x[j]):j+=1
            if j-i>=2:
                T[-1]+=[cap]+[k for g in x[i:j] for k in ss(g)[0]]+[cap];G+=j-i;i=j;continue
            g=x[i];i+=1
            z=None if ambito=='alphabetic' and not u11.U.category(g[0]).startswith(('L','Nl')) else r(g)
            if z:T[-1]+=z[0];G+=1
            else:T.append([])
        return T,G
def main():
    if len(sys.argv)<2:
        for f in('iso-spanish','ortho4x12-spanish','corne-spanish','sofle-spanish'):
            m=Medidor(json.load(open(f'/tmp/tecl/{f}.json')));print(f)
            for x in('de','ee','rt','be','eb','cw','ex','te','gd','ni','sc','rd','fe','aq','fj','de be','1','A','á','Á',' '):
                T,G=m.trozos(x);z=m.mide(T);print('  ',repr(x),round(z['total'],7),{k:v for k,v in z.items() if k in('lsb','una','dos','una_larga','dos_larga') and v},z['filas'])
        return
    E,C=sys.argv[1:3];N=int(sys.argv[3]) if len(sys.argv)>3 else 60;R=random.Random(1414);D=tempfile.mkdtemp();mal=hechos=sin=0
    ALF="aeiosntr  aeiosntr lmñç ÁÁÉÉÍÓÚÑÇ áéíóúü AEIOSNTRMLKXQZ bcdfghjkpqvwxyz .,;:¿?¡!()12345 \n@#€[]{}|\\ªº<>-_'\"ß漢^~`´¨"
    for f in sorted(os.listdir(C)):
        if not f.endswith('.json'):continue
        base=json.load(open(f'{C}/{f}'))
        for i in range(N):
            doc=json.loads(json.dumps(base))
            if R.random()<.12:
                doc['fingering']['rest'].pop(R.choice(sorted(doc['fingering']['rest'])))
            json.dump(doc,open(D+'/k.json','w'))
            x=''.join(R.choice('aAbBñÑéÉÁ .1' if i%3==0 else ALF) for _ in range(R.randint(1,120)))
            open(D+'/t.txt','w',newline='').write(x)
            um=R.choice([1.0,1.0,1.25,.25,.75,1.5,3.0,1.03])
            o=dict(scope=R.choice(['text','alphabetic']),shift=R.choice(['opposite','left','right']),thumbs=R.choice(['include','exclude']),lsb=f'{um:g}')
            m=Medidor(doc);caps=R.random()<.4 and any(k in m.d for k in m.t.fun['caps'])
            r=subprocess.run([E,D+'/k.json',D+'/t.txt']+[f'{k}={v}' for k,v in o.items()]+(['caps'] if caps else []),capture_output=True,text=True)
            if r.returncode:print('ERROR',f,repr(x),o,caps,r.stderr[:300]);mal+=1;continue
            v=json.loads(r.stdout)
            T,G=m.trozos(x,o['shift'],caps,o['scope']);e=m.mide(T,um);hechos+=1
            pr=[]
            if 'faltan' in e:
                sin+=1
                if sorted(v['faltan'])!=e['faltan']:pr.append(('faltan',e['faltan'],v['faltan']))
                pr+=[(k,None,v[k]) for k in('total','sin','alcance','lsb','una','dos','una_larga','dos_larga','filas') if v[k] is not None]
            elif G:
                if v['faltan']:pr.append(('faltan',[],v['faltan']))
                for k,w in(('total',e['total']/G),('sin',e['sin']/G),('alcance',e['alcance']/e['A'])):
                    if v[k] is None or abs(v[k]-w)>1e-9*(1+w):pr.append((k,w,v[k]))
                for d,w in e['dedo'].items():
                    if v['dedo'][d] is None or abs(v['dedo'][d]-w/G)>1e-9*(1+w):pr.append((d,w/G,v['dedo'][d]))
                for k in('lsb','una','dos','una_larga','dos_larga'):
                    if v[k]!=[e[k],e['B']]:pr.append((k,[e[k],e['B']],v[k]))
                if v['filas']!=e['filas']:pr.append(('filas',e['filas'],v['filas']))
                ids=[q['id'] for q in doc['geometry']['keys']];P=lambda p:(ids.index(p[0]),ids.index(p[1]))
                for k in('lsb','dos'):
                    w=sorted(e['pares'].get(k,{}).items(),key=lambda z:(-z[1],P(z[0])))[:10]
                    if [[a,b,c] for(a,b),c in w]!=v['pares'][k]:pr.append(('pares '+k,w,v['pares'][k]))
            if pr:
                mal+=1
                if mal<10:print(f,repr(x),o,caps,pr[:4])
    print('textos',hechos,'sin reposo',sin,'diferencias',mal);sys.exit(bool(mal))
if __name__=='__main__':main()
