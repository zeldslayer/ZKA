"""u14b.py: esfuerzo por perfil (docs/ENCARGO-U14B.md). Sin argumentos, los valores esperados.
u14b.py MEDIDAS CARPETA [N]: compara con examples/esfuerzo.rs, que recibe TECLADO TEXTO PERFIL.json y opciones."""
import sys,os,json,math,random,copy,subprocess,tempfile
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import u11,u14a
DED=['LP','LR','LM','LI','LT','RT','RI','RM','RR','RP']
def perfil(p,r,m,i,t=1.0,formula='straight',sube=1.0,baja=1.0,lado=2.0,par=True):
    d=dict(P=p,R=r,M=m,I=i,T=t)
    return dict(formula=formula,dedos={f:d[f[1]] for f in DED},sube=sube,baja=baja,lado=lado,mismo=[2.5,3.0,4.0] if par else [0]*3,pr=[.5,1.0,1.5] if par else [0]*3,rm=[.1,.2,.3] if par else [0]*3,mi=[0.0]*3,lsb=1.0 if par else 0.0)
FAB=dict(balanced=perfil(1.6,1.3,1.1,1.0),light=perfil(1.2,1.1,1.0,1.0),strength=perfil(2.8,1.4,1.0,1.0),distance=perfil(1,1,1,1,lado=1.0,par=False))
def con(doc,p):
    d=copy.deepcopy(doc);c=False
    for k in d['geometry']['keys']:
        if k.get('shared_thumb') and d['fingering']['fingers'].get(k['id']) in('LT','RT'):d['fingering']['fingers'][k['id']]=p;c=True
    return d,c
def tecla(m,P,q):
    x,y=m.desde(q);v=abs(y)*(P['sube'] if y<0 else P['baja']);l=abs(x)*P['lado'];f=P['dedos'][m.d[q]]
    return f*(1+(v+l if P['formula']=='sum' else math.hypot(v,l) if P['formula']=='straight' else math.log2(1+math.hypot(v,l))))
def pareja(m,P,a,b,lsb):
    """-> {clase: castigo}"""
    f,g=m.d[a],m.d[b]
    if a==b or f[0]!=g[0]:return{}
    (xa,ya),(xb,yb)=m.desde(a),m.desde(b);dy=abs(ya-yb);n=2 if dy>=1.75-1e-9 else 1 if dy>=.75-1e-9 else 0
    if f==g:return{'mismo':P['mismo'][n]}
    c=''.join(sorted(f[1]+g[1]));k={'PR':'pr','MR':'rm','IM':'mi'}.get(c)
    if not k:return{}
    o={k:P[k][n]}
    fuera=(xa-xb) if u14a.RG[f[1]]<u14a.RG[g[1]] else (xb-xa)
    if fuera>=lsb-1e-9:o['lsb']=P['lsb']
    return o
def mide(doc,x,P,modo='opposite',caps=False,ambito='text',lsb=1.0):
    S=[]
    for p in('LT','RT'):
        d,c=con(doc,p);m=u14a.Medidor(d);T,G=m.trozos(x,modo,caps,ambito);us={m.d[q] for t in T for q in t}
        r=dict(G=G,faltan={f for f in us if f not in m.rest},dedo={f:0.0 for f in DED},clase={k:0.0 for k in('mismo','pr','rm','mi','lsb')},pares={},comp=any(q in [k['id'] for k in doc['geometry']['keys'] if k.get('shared_thumb')] for t in T for q in t))
        if not r['faltan']:
            for t in T:
                for i,q in enumerate(t):
                    r['dedo'][m.d[q]]+=tecla(m,P,q)
                    if i:
                        for k,v in pareja(m,P,t[i-1],q,lsb).items():
                            r['clase'][k]+=v
                            if v:r['pares'][t[i-1],q]=r['pares'].get((t[i-1],q),0)+v
        S.append(r)
        if not c:S.append(r);break
    a,b=S
    if a['comp'] and a['G']!=b['G']:a=b=a if a['G']>b['G'] else b
    if not a['comp']:b=a
    f=sorted(a['faltan']|b['faltan'])
    if f:return dict(faltan=f)
    G=a['G']
    if not G:return dict(G=0)
    h=lambda k:{z:(a[k].get(z,0)+b[k].get(z,0))/2/G for z in a[k].keys()|b[k].keys()}
    D,C,Q=h('dedo'),h('clase'),h('pares')
    return dict(G=G,teclas=sum(D.values()),parejas=sum(C.values()),total=sum(D.values())+sum(C.values()),dedo=D,clase=C,pares=Q)
if __name__=='__main__' and len(sys.argv)<2:
    iso=json.load(open('/tmp/mio/p/isoes.json'));m=u14a.Medidor(iso);ids={}
    for q,l in iso['letters'].items():ids[l.get('plain',{}).get('text')]=q
    print('teclas');
    for n in FAB:print(' ',n,{c:round(tecla(m,FAB[n],ids[c]),4) for c in 'fgeapqbz'})
    for fo in('sum','straight','log'):print(' ',fo,{c:round(tecla(m,dict(FAB['balanced'],formula=fo),ids[c]),4) for c in 'fgeapqbz'})
    for x in('f','ee','de','as','aq','sx','be','te','a b','á','A'):
        print(repr(x),{n:tuple(round(mide(iso,x,FAB[n])[k]*mide(iso,x,FAB[n])['G'],4) for k in('teclas','parejas')) for n in FAB},{k:v for k,v in mide(iso,x,FAB['balanced'])['clase'].items() if v})

def escribe(P,ruta):
    json.dump({'format':'ZKA-EFFORT','version':1,'name':'prueba','copied_from':'light','formula':P['formula'],'fingers':P['dedos'],'movements':{'up':P['sube'],'down':P['baja'],'side':P['lado']},'penalties':{'same_finger':P['mismo'],'pinky_ring':P['pr'],'ring_middle':P['rm'],'middle_index':P['mi'],'lsb':P['lsb']}},open(ruta,'w'))
def comparar(E,C,N):
    R=random.Random(1420);D=tempfile.mkdtemp();mal=hechos=sin=0
    ALF="aeiosntr   aeiosntr lmñç ÁÉÑ áéíóúü AEIOSNTRMLKXQZ bcdfghjkpqvwxyz .,;:¿?¡!()12345 \n@#€[]{}|\\ªº<>-_'\"ß~^`´¨"
    KL=dict(mismo='same_finger',pr='pinky_ring',rm='ring_middle',mi='middle_index',lsb='lsb')
    for f in sorted(os.listdir(C)):
        if not f.endswith('.json'):continue
        base=json.load(open(f'{C}/{f}'))
        for i in range(N):
            doc=copy.deepcopy(base);F=doc['fingering']
            for p in('LT','RT'):
                if p not in F['rest'] and R.random()<.9:
                    z=[k['id'] for k in doc['geometry']['keys'] if F['fingers'].get(k['id'])==p or(k.get('shared_thumb') and F['fingers'].get(k['id']) in('LT','RT'))]
                    if z:F['rest'][p]=R.choice(z)
            if R.random()<.05:F['rest'].pop(R.choice(sorted(F['rest'])))
            if i%2:P=copy.deepcopy(R.choice(list(FAB.values())));P['formula']=R.choice(['sum','straight','log'])
            else:
                w=lambda:R.choice([0,1,round(R.random()*10,2),10])
                P=dict(formula=R.choice(['sum','straight','log']),dedos={d:w() for d in DED},sube=w(),baja=w(),lado=w(),lsb=w(),**{k:[w(),w(),w()] for k in('mismo','pr','rm','mi')})
            json.dump(doc,open(D+'/k.json','w'));escribe(P,D+'/p.json');x=''.join(R.choice('aAbBñ  É.@' if i%3==0 else ALF) for _ in range(R.randint(1,100)));open(D+'/t.txt','w',newline='').write(x)
            o=dict(scope=R.choice(['text','alphabetic']),shift=R.choice(['opposite','left','right']));um=R.choice([1.0,1.25,.5]);t=u11.Teclado(doc);caps=R.random()<.3 and any(k in t.dedo for k in t.fun['caps'])
            r=subprocess.run([E,D+'/k.json',D+'/t.txt',D+'/p.json']+[f'{k}={v}' for k,v in o.items()]+[f'lsb={um:g}']+(['caps'] if caps else []),capture_output=True,text=True)
            if r.returncode:
                mal+=1
                if mal<6:print('ERROR',f,repr(x),r.stderr[:300])
                continue
            v=json.loads(r.stdout);e=mide(doc,x,P,o['shift'],caps,o['scope'],um);hechos+=1;pr=[];ig=lambda a,b:b is not None and abs(a-b)<=1e-9*(1+abs(a))
            if 'faltan' in e:
                sin+=1
                if sorted(v['unrested'])!=e['faltan'] or v['total'] is not None or v['keys'] is not None:pr.append((e['faltan'],v['unrested'],v['total']))
            elif e['G']:
                for a,b in(('total','total'),('teclas','keys'),('parejas','pairs')):
                    if not ig(e[a],v[b]):pr.append((a,e[a],v[b]))
                for d in DED:
                    if not ig(e['dedo'].get(d,0),v['fingers'][d]):pr.append((d,e['dedo'].get(d),v['fingers'][d]))
                for a,b in KL.items():
                    if not ig(e['clase'].get(a,0),v['kinds'][b]):pr.append((b,e['clase'].get(a),v['kinds'][b]))
                ids=[k['id'] for k in doc['geometry']['keys']];Q=sorted(e['pares'].items(),key=lambda z:(-round(z[1],11),ids.index(z[0][0]),ids.index(z[0][1])))[:10]
                if [list(p) for p,_ in Q]!=[h[:2] for h in v['heaviest']] or any(not ig(c,h[2]) for(_,c),h in zip(Q,v['heaviest'])):pr.append(('pesan',Q[:3],v['heaviest'][:3]))
            if not e.get('faltan'):
                ms=[u14a.Medidor(con(doc,p)[0]) for p in('LT','RT')]
                for k in doc['geometry']['keys']:
                    q=k['id'];w=[tecla(m,P,q) if q in m.d and m.d[q] in m.rest else None for m in ms];w=None if None in w else sum(w)/2;z=v['key'].get(q)
                    if (w is None)!=(z is None) or(w is not None and not ig(w,z)):pr.append(('tecla '+q,w,z))
            if pr:
                mal+=1
                if mal<8:print(f,repr(x),o,caps,um,pr[:3])
    print('textos',hechos,'sin reposo',sin,'diferencias',mal);return mal

if __name__=='__main__' and len(sys.argv)>2:sys.exit(bool(comparar(sys.argv[1],sys.argv[2],int(sys.argv[3]) if len(sys.argv)>3 else 60)))
