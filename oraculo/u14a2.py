"""u14a2.py [EVALUAR MEDIDAS CARPETA [N]]: la barra con los dos pulgares (docs/ENCARGO-U14A2.md 1).
Escribe el texto entero con las compartidas en el pulgar izquierdo, otra vez con ellas en el derecho, y
promedia sucesos y ventanas. EVALUAR es examples/evaluar.rs; MEDIDAS, u14a_medidas.rs."""
import sys,os,json,random,subprocess,tempfile,copy,math
from fractions import Fraction as Fr
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import u11,u14a
TRES={'sfs1_same','sfs1_other','in3','out3','in3_thumb','out3_thumb','redirect','redirect_thumb','weak_redirect','alternate3','two_one','one_two','one_hand','community_in','community_out'}
def con(doc,p):
    d=copy.deepcopy(doc)
    for k in d['geometry']['keys']:
        if k.get('shared_thumb') and d['fingering']['fingers'].get(k['id']) in('LT','RT'):d['fingering']['fingers'][k['id']]=p
    return d
def compartidas(doc):return [k['id'] for k in doc['geometry']['keys'] if k.get('shared_thumb') and doc['fingering']['fingers'].get(k['id']) in('LT','RT')]
def esperado(doc,x,o,caps,um=1.0):
    """-> (que, metricas medias, medidas medias)"""
    S=[]
    for d in(con(doc,'LT'),con(doc,'RT')):
        t=u11.Teclado(d);c=caps and any(k in t.dedo for k in t.fun['caps'])
        e=u11.expande(t,[list(x)],o['shift'],c,o['scope']);m=u11.metricas(t,e,o['thumbs'])
        M=u14a.Medidor(d);T,G=M.trozos(x,o['shift'],c,o['scope']);S.append((m,M.mide(T,um),G))
    pulsa=any(k in S[i][0]['keys'] for i in(0,1) for k in compartidas(doc))
    if not pulsa:return('sin',)+tuple(S[0])
    (ml,al,gl),(mr,ar,gr)=S
    if ml['missing']!=mr['missing']:
        a=doc['fingering']['fingers'][compartidas(doc)[0]]
        i=0 if gl>gr else 1 if gr>gl else 'LR'.index(a[0])
        return('LR'[i],)+tuple(S[i])
    m={}
    for k,v in ml.items():
        w=mr[k]
        if k in('fingers','keys'):m[k]={d:Fr(v.get(d,0)+w.get(d,0),2) for d in v.keys()|w.keys()}
        elif k in('missing','unique','graphemes','required'):assert v==w;m[k]=v
        elif isinstance(v,tuple):m[k]=(Fr(v[0]+w[0],2),Fr(v[1]+w[1],2))
        else:m[k]=Fr(v+w,2)
    if 'faltan' in al or 'faltan' in ar:a={'faltan':sorted(set(al.get('faltan',[]))|set(ar.get('faltan',[])))}
    else:
        a={k:(al[k]+ar[k])/2 for k in('total','sin','alcance')}
        for k in('A','B','lsb','una','dos','una_larga','dos_larga'):a[k]=Fr(al[k]+ar[k],2)
        a['dedo']={f:(al['dedo'][f]+ar['dedo'][f])/2 for f in al['dedo']};a['filas']=[Fr(p+q,2) for p,q in zip(al['filas'],ar['filas'])]
        a['pares']={c:{p:Fr(al['pares'].get(c,{}).get(p,0)+ar['pares'].get(c,{}).get(p,0),2) for p in al['pares'].get(c,{}).keys()|ar['pares'].get(c,{}).keys()} for c in('lsb','dos')}
    return 'dos',m,a,gl
def muestra():
    b=json.load(open('/tmp/tecl/iso-spanish.json'));o=dict(shift='opposite',scope='text',thumbs='include')
    f=lambda v:tuple(map(str,v)) if isinstance(v,tuple) else str(v)
    c=copy.deepcopy(b);c['fingering']['rest'].update(LT='A03',RT='A04');b['fingering']['rest'].update(LT='A03',RT='A03')
    for n,d,x in(('iso',b,'a b'),('iso',b,' @'),('iso',b,'a  b'),('RT en A04',c,'a b')):
        q,m,a,G=esperado(d,x,o,False);print(n,repr(x),q,{k:f(v) for k,v in m.items() if isinstance(v,tuple) and v[0]},{k:str(v) for k,v in m['fingers'].items() if v},'total',round(a['total'],7),'RT',a['dedo']['RT'])
def main():
    if len(sys.argv)<2:return muestra()
    E,MD,C=sys.argv[1:4];N=int(sys.argv[4]) if len(sys.argv)>4 else 60;R=random.Random(1415);D=tempfile.mkdtemp();mal=hechos=0;que={}
    ALF="aeiosntr   aeiosntr lmñç ÁÉÑ áéíóúü AEIOSNTRMLKXQZ bcdfghjkpqvwxyz .,;:¿?¡!()12345 \n@#€[]{}|\\ªº<>-_'\"ß~^`´¨"
    for f in sorted(os.listdir(C)):
        if not f.endswith('.json'):continue
        base=json.load(open(f'{C}/{f}'))
        for i in range(N):
            doc=copy.deepcopy(base);F=doc['fingering'];pul=[k for k in F['fingers'] if F['fingers'][k] in('LT','RT')]
            for k in doc['geometry']['keys']:
                if k['id'] in pul and R.random()<.25:k['shared_thumb']=True
                if k.get('shared_thumb') and R.random()<.3:F['fingers'][k['id']]=R.choice(['LT','RT'])
            sh=compartidas(doc)
            for p in('LT','RT'):
                pos=[k for k in pul if F['fingers'][k]==p or k in sh]
                F['rest'].pop(p,None)
                if pos and R.random()<.93:F['rest'][p]=R.choice(pos)
            if R.random()<.15 and sh:                      # AltGr en la misma tecla o cambiada de sitio: un pulgar no llega
                a=[k for k,v in doc['letters'].items() if v.get('plain',{}).get('function')=='altgr'] if all(isinstance(v,dict) for v in doc['letters'].values()) else []
                for k in a:
                    if k in F['fingers'] and F['fingers'][k] in('LT','RT'):F['fingers'][k]=R.choice(['LT','RT'])
                for p in('LT','RT'):
                    z=F['rest'].get(p)
                    if z and F['fingers'][z]!=p and z not in sh:F['rest'].pop(p)
            json.dump(doc,open(D+'/k.json','w'));x=''.join(R.choice('aAbBñ  É.@' if i%3==0 else ALF) for _ in range(R.randint(1,100)))
            open(D+'/t.txt','w',newline='').write(x)
            um=R.choice([1.0,1.25,.5]);o=dict(scope=R.choice(['text','alphabetic']),shift=R.choice(['opposite','left','right']),thumbs=R.choice(['include','exclude']))
            t=u11.Teclado(doc);caps=R.random()<.3 and any(k in t.dedo for k in t.fun['caps'])
            arg=[D+'/k.json',D+'/t.txt']+[f'{k}={v}' for k,v in o.items()]+(['caps'] if caps else [])
            ra,rb=[subprocess.run([p]+arg+z,capture_output=True,text=True) for p,z in((E,[]),(MD,[f'lsb={um:g}']))]
            if ra.returncode or rb.returncode:
                mal+=1
                if mal<9:print('ERROR',f,repr(x),o,caps,ra.stderr[:200],rb.stderr[:200])
                continue
            v,w=json.loads(ra.stdout),json.loads(rb.stdout);q,m,a,G=esperado(doc,x,o,caps,um);que[q]=que.get(q,0)+1;pr=[];hechos+=1
            racha=caps and t.fun['caps'][0] in m['keys']
            for k,y in m.items():
                if k=='missing' or k=='unique':
                    if (list(y) if k=='unique' else y)!=v[k]:pr.append((k,y,v[k]))
                elif isinstance(y,dict):
                    p={c:float(n) for c,n in y.items() if n};z={c:n for c,n in v[k].items() if n}
                    if p!=z:pr.append((k,p,z))
                elif isinstance(y,tuple):
                    p=None if k in TRES and racha else [float(n) for n in y]
                    if p!=v[k]:pr.append((k,p,v[k]))
                elif float(y)!=v[k]:pr.append((k,float(y),v[k]))
            if 'faltan' in a:
                if sorted(w['faltan'])!=a['faltan'] or w['total'] is not None or w['lsb'] is not None or w['filas'] is not None:pr.append(('faltan',a['faltan'],w['faltan'],w['total']))
            elif G:
                if w['faltan']:pr.append(('faltan',[],w['faltan']))
                for k,y in[('total',a['total']/G),('sin',a['sin']/G),('alcance',a['alcance']/float(a['A']))]:
                    if w[k] is None or abs(w[k]-y)>1e-9*(1+y):pr.append((k,y,w[k]))
                for d,y in a['dedo'].items():
                    if w['dedo'][d] is None or abs(w['dedo'][d]-y/G)>1e-9*(1+y):pr.append((d,y/G,w['dedo'][d]))
                for k in('lsb','una','dos','una_larga','dos_larga'):
                    if w[k]!=[float(a[k]),float(a['B'])]:pr.append((k,(a[k],a['B']),w[k]))
                if w['filas']!=[float(n) for n in a['filas']]:pr.append(('filas',a['filas'],w['filas']))
                ids=[z['id'] for z in doc['geometry']['keys']];P=lambda p:(ids.index(p[0]),ids.index(p[1]))
                for k in('lsb','dos'):
                    y=[[p[0],p[1],float(c)] for p,c in sorted(a['pares'].get(k,{}).items(),key=lambda z:(-z[1],P(z[0])))[:10]]
                    if y!=w['pares'][k]:pr.append(('pares '+k,y,w['pares'][k]))
            if pr:
                mal+=1
                if mal<9:print(f,q,repr(x),o,caps,pr[:3])
    print('textos',hechos,que,'diferencias',mal);sys.exit(bool(mal))
main()
