"""Compara byte a byte dos binarios de zka: u13_igual.py VIEJO NUEVO REPO"""
import itertools,os,shutil,subprocess,sys,tempfile,hashlib
viejo,nuevo,repo=map(os.path.abspath,sys.argv[1:4])
T={'mix.txt':"La OTAN y la ONU firmaron en ESPAÑA. ¿Qué pingüino? ¤ ∑ «no»\n- uno\n- dos\nÀ bientôt, garçon €5 [ok] {x} a\u0301\n"*9,
   'raya.txt':"- punto\n\n"*150,'vacio.txt':"\n",'corto.txt':"sdk sdf",'kana.txt':"かな漢字 abc\n"*5}
presets=['ansi','iso','jis','corne','sofle','ferris','ergodox','ortho4x12']
def correr(b,d):
    log=[]
    def z(*a):
        r=subprocess.run([b,*a],cwd=d,capture_output=True,timeout=600)
        log.append((a,r.returncode,r.stdout,r.stderr)); return r
    for n,t in T.items(): open(os.path.join(d,n),'w',encoding='utf-8').write(t)
    shutil.copy(repo+'/tests/data/concordancia/orgullo.txt',d)
    for n in [*T,'orgullo.txt']: z('corpus','import',n[:-4],n)
    z('help');z('--lang','en','help');z('compose')
    z('corpus','import','sinn3','mix.txt','--families','n1+n2');z('corpus','import','quita','mix.txt','--remove','a')
    z('compose','mix','mezcla','mix=0.25','corto=0.75');z('compose','sum','suma','mix','corto');z('compose','mix','rara','mix=1','sinn3=1')
    z('--lang','en','compose','list');z('corpus','list')
    for p in presets: z('keyboard','new',p+'.json','--preset',p)
    z('keyboard','import','k.json','nada.kle')
    shutil.copy(repo+'/tests/data/concordancia/teclado-30.json',d); 
    shutil.copy(d+'/iso.json',d+'/edit.json')
    for a in (['finger','teclado-30.json','a','--clear'],['set','edit.json','C10','a'],['set','edit.json','B03','--clear'],['set','edit.json','D07','--hold-layer','num'],['set','edit.json','C08','5','--layer','num'],['finger','edit.json','E05','--clear'],['set','edit.json','B05','--dead','´'],['swap','edit.json','D03','C04'],['swap','edit.json','C01','C02','--level','shift'],['export','edit.json','x.kle.json','--format','kle'],['export','edit.json','x.svg','--with-fingers']): z('keyboard',*a)
    tec=[p+'.json' for p in presets]+['teclado-30.json','edit.json','no.json']
    obj=['mix','raya','vacio','corto','kana','orgullo','sinn3','quita','compose:suma','compose:mezcla','compose:rara','external:x','nada','mix@9']
    ops=[[],['--decimals','0'],['--decimals','8'],['--scope','alphabetic'],['--thumbs','exclude'],['--shift','left'],['--shift','right'],['--caps-lock'],['--key','a=C01'],['--key','a=C10'],['--key','é=E'],['--scope','x']]
    n=0
    for t in tec:
        for o in obj:
            for i,op in enumerate(ops):
                if o=='orgullo' and i not in(0,2,7): continue
                for l in ([],['--lang','en']):
                    n+=1; rep=['--report',f'r{n}.html'] if n%3==0 else []
                    z(*l,'keyboard','analyze',t,o,*op,*rep)
    for t in tec:
        for l in ([],['--lang','en']): z(*l,'keyboard','show',t)
    for o in obj[:11]:
        for l in ([],['--lang','en']):
            for f in ('n1','n2','n3','s1'): z(*l,'stats','show',o,'--family',f)
            z(*l,'profile','show',o);z(*l,'profile','compare',o,'corto');z(*l,'stats','compare',o,'mix');z(*l,'stats','export',o,f'e{o.replace(":","_")}{len(l)}.csv')
            z(*l,'stats','export',o,f'h{o.replace(":","_")}{len(l)}.html')
    fich={f:open(os.path.join(d,f),'rb').read() for f in sorted(os.listdir(d)) if f.endswith(('.html','.csv','.json'))}
    return log,fich
R=[]
for b in(viejo,nuevo):
    d=tempfile.mkdtemp();s=os.path.join(d,'zona');os.mkdir(s);R.append((correr(shutil.copy(b,os.path.join(d,'zka')),s),d))
(a,fa),(b,fb)=R[0][0],R[1][0]
if '-comunidad' in sys.argv:
    # nombres y explicaciones de la vista comunitaria fuera; las cifras de su fila quedan
    import re
    N=[('roll_in','roll con cambio de mano, hacia dentro','roll with a hand switch, inwards'),('roll_out','roll con cambio de mano, hacia fuera','roll with a hand switch, outwards'),('onehand_in','tres con una mano, hacia dentro','three with one hand, inwards'),('onehand_out','tres con una mano, hacia fuera','three with one hand, outwards'),('alternate','alternancia de tres','three-key alternation'),('bad_redirect','redirect malo','bad redirect'),('redirect','redirect','redirect')]
    def M(t):
        s=t.decode('utf-8','surrogateescape')
        for k,e,i in N: s=s.replace('Comunidad: '+e,'community.'+k).replace('Community: '+i,'community.'+k)
        s=re.sub(r'(community\.\w+</(?:th|td|dt|b|strong)>\s*<(?:td|dd|span|p)[^>]*>)[^<0-9]*(?=<)',r'\1',s)
        return re.sub(' +',' ',s).encode('utf-8','surrogateescape')
    a,b=[[(x[0],x[1],M(x[2]),M(x[3])) for x in l] for l in(a,b)];fa,fb=[{k:M(v) for k,v in f.items()} for f in(fa,fb)]
if '-u14' in sys.argv:
    # U14-A solo añade: lo viejo debe seguir entero y en orden dentro de lo nuevo (huecos de columna aparte)
    import re
    def L(t):
        s=t.decode('utf-8','surrogateescape')
        for v,n in(('No se mide la distancia, el esfuerzo ni la comodidad.','No se mide el esfuerzo ni la comodidad.'),('Distance, effort and comfort are not measured.','Effort and comfort are not measured.')):s=s.replace(v,n)
        s=re.sub(r'Effort\s+and comfort','Effort and comfort',s)
        s=re.sub(r'[^.<>]*(?:recorrido es una estimaci|[Tt]ravel is an estimate)[^.]*\. ?','',s)
        return [re.sub('[ ─-]+',' ',x).strip() for x in re.split(r'\n|(?=<(?:tr|dt|dd|section|h2|p|li))',s)]
    def N(v,n):
        if v==n:return n
        # «ninguno» en los avisos deja su sitio al aviso de reposo que falta (Q168)
        falta=re.search('no tienen? reposo|(?:has|have) no rest',n.decode('utf-8','replace'))
        i=iter(L(n));return v if all(any(x==y for y in i) for x in L(v) if not(falta and re.sub('<.*?>','',x) in('ninguno','none'))) else n
        i=iter(L(n));return v if all(any(x==y for y in i) for x in L(v)) else n
    b=[(y[0],y[1],N(x[2],y[2]),N(x[3],y[3])) for x,y in zip(a,b)];fb={k:N(fa[k],v) if k in fa else v for k,v in fb.items()}
if '-medio' in sys.argv:
    import re
    M=lambda t:re.sub(b' +',b' ',t.replace('Corazón'.encode(),b'Medio').replace('corazón'.encode(),b'medio'))
    a,b=[[(x[0],x[1],M(x[2]),M(x[3])) for x in l] for l in(a,b)];fa,fb=[{k:M(v) for k,v in f.items()} for f in(fa,fb)]
mal=0
for x,y in zip(a,b):
    da,db=R[0][1].encode(),R[1][1].encode()
    if (x[1],x[2].replace(da,b'D'),x[3].replace(da,b'D'))!=(y[1],y[2].replace(db,b'D'),y[3].replace(db,b'D')):
        mal+=1
        if mal<6: print('DIFIERE',x[0],x[1],y[1],x[2][:300],y[2][:300],x[3][:200],y[3][:200])
df=[f for f in fa.keys()|fb.keys() if fa.get(f)!=fb.get(f)]
import collections
err=collections.Counter((x[1],' '.join(x[0][:3]),x[3].decode()[:90]) for x in a if x[1])
if '-v' in sys.argv: [print(k,v) for k,v in err.most_common(45)]
print('órdenes',len(a),'códigos',dict(collections.Counter(x[1] for x in a)),'distintas',mal,'| archivos',len(fa),'distintos',len(df),df[:5])
sys.exit(bool(mal or df))
