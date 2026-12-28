"""u11_azar.py EVALUAR CARPETA_TECLADOS: compara examples/evaluar.rs con el recorrido del texto."""
import sys,json,random,subprocess,tempfile,os,itertools
sys.path.insert(0,os.path.dirname(__file__));import u11
E,C=sys.argv[1:3];N=int(sys.argv[3]) if len(sys.argv)>3 else 60;T=tempfile.mkdtemp();R=random.Random(11);mal=0;hechos=0
TRES={'sfs1_same','sfs1_other','in3','out3','in3_thumb','out3_thumb','redirect','redirect_thumb','weak_redirect','alternate3','two_one','one_two','one_hand','community_in','community_out'}
ALF="aeiosntr  aeiosntr lmñç ÁÉáéíóúü AEIOSNTRMLKXQZ .,;:¿?¡!()12345 \n@#€[]{}|\\ªº<>-_'\"ß漢^~`´¨"
def texto():
    m=R.random();n=R.randint(1,90)
    if m<.35:return ''.join(R.choice('aAbBñÑéÉ .1') for _ in range(n))
    if m<.5:return ''.join(R.choice('asdfjkl ') for _ in range(n))
    return ''.join(R.choice(ALF) for _ in range(n))
def sfs(t,seg,d):
    a=b=c=0
    for s in seg:
        for i in range(len(s)-d-1):
            c+=1;p,q=s[i],s[i+d+1]
            if t.dedo[p]==t.dedo[q]:a+=p==q;b+=p!=q
    return [a,b,c]
for f in sorted(os.listdir(C)):
    if not f.endswith('.json'):continue
    doc=json.load(open(f'{C}/{f}'))
    for i in range(N):
        x=texto();open(T+'/t.txt','w',newline='').write(x);x=[g for g in x]
        o=dict(scope=R.choice(['text','alphabetic']),thumbs=R.choice(['include','exclude']),shift=R.choice(['opposite','left','right']));caps=R.random()<.4
        t=u11.Teclado(doc)
        if caps and not any(k in t.dedo for k in t.fun['caps']):caps=False
        r=subprocess.run([E,f'{C}/{f}',T+'/t.txt']+[f'{k}={v}' for k,v in o.items()]+(['caps'] if caps else []),capture_output=True,text=True)
        if r.returncode:print('ERROR',f,repr(''.join(x)),o,caps,r.stderr[:300]);mal+=1;continue
        z=json.loads(r.stdout);e=u11.expande(t,[x],o['shift'],caps,o['scope']);m=u11.metricas(t,e,o['thumbs'])
        ma=u11.mayusculas([x]);m['capitals']=ma
        racha=caps and t.fun['caps'][0] in m['keys']
        def dif(que,a,b):
            global mal,hechos
            hechos+=1
            if a!=b:
                mal+=1
                if mal<25:print(f,que,'oraculo',a,'zka',b,repr(''.join(x)),o,caps)
        for k,v in m.items():
            if k in('missing','fingers','keys'):dif(k,{a:b for a,b in v.items() if b},{a:b for a,b in z[k].items() if b})
            else:
                w=list(v) if isinstance(v,tuple) else v
                if k in TRES and racha:w=None
                dif(k,w,z[k])
        unit=all(len(t.ruta(g,o['shift'])[0])==1 for g in set(x) if t.ruta(g,o['shift']))
        nada=len(e[0])<=1 and m['activations']==len(x)
        for d in(2,3):
            y=z[f'sfs{d}']
            if y is not None or (unit and nada and not racha):dif(f'sfs{d}',sfs(t,e[0],d) ,y)
        if o['thumbs']=='include' and any(k in t.comp for k in m['keys']):
            t2=u11.Teclado(doc,True);m2=u11.metricas(t2,u11.expande(t2,[x],o['shift'],caps,o['scope']));q=z['other_thumb']
            if q is None:dif('other_thumb','algo',None)
            else:
                for k in('alt','same_hand','sfb','sfs1_same','sfs1_other','graphemes','required'):
                    if k in q:
                        w=list(m2[k]) if isinstance(m2[k],tuple) else m2[k]
                        if k in TRES and racha:w=None
                        dif('pulgar '+k,w,q[k])
        else:dif('other_thumb',None,z['other_thumb'])
print('comprobaciones',hechos,'diferencias',mal);sys.exit(bool(mal))
