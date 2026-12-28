"""Oraculo de U10. Uso: u10.py ZKA CARPETA_PRESETS [layouts.json del editor KLE]
Lector de KLE escrito desde serial.js del editor, sin ver el codigo de ZKA."""
import html,json,math,random,subprocess,sys,tempfile,os,csv,unicodedata
import xml.etree.ElementTree as ET
Z,PR=sys.argv[1:3]; T=tempfile.mkdtemp(); fallos=[]; hechos=0
env={**os.environ,'ZKA_LANG':'es'}; env.pop('ZKA_PROJECT',None)
def z(*a): return subprocess.run([Z,'keyboard',*a],capture_output=True,text=True,cwd=T,env=env)
def ok(c,*m):
    global hechos; hechos+=1
    if not c: fallos.append(m); print('FALLO',*[str(x)[:300] for x in m])
MAPA=[[0,6,2,8,9,11,3,5,1,4,7,10],[1,7,-1,-1,9,11,4,-1,-1,-1,-1,10],[3,-1,5,-1,9,11,-1,-1,4,-1,-1,10],[4,-1,-1,-1,9,11,-1,-1,-1,-1,-1,10],
[0,6,2,8,10,-1,3,5,1,4,7,-1],[1,7,-1,-1,10,-1,4,-1,-1,-1,-1,-1],[3,-1,5,-1,10,-1,-1,-1,4,-1,-1,-1],[4,-1,-1,-1,10,-1,-1,-1,-1,-1,-1,-1]]
def leer(rows):
    x=y=cx=cy=rx=ry=r=0.;w=h=1.;x2=y2=w2=h2=0.;a=4;g=d=False;out=[];w2=h2=0
    for fila in rows:
        if isinstance(fila,dict): continue
        for it in fila:
            if isinstance(it,str):
                W2=w2 or w;H2=h2 or h
                if not d and not g:
                    t=math.radians(r);px,py=x+w/2-rx,y+h/2-ry
                    lab={}
                    for i,l in enumerate(it.split('\n')[:12]):
                        if l and MAPA[a][i]>=0: lab[MAPA[a][i]]=l
                    ex=None if (x2,y2,W2,H2)==(0,0,w,h) else [x2,y2,W2,H2]
                    out.append(dict(x=rx+px*math.cos(t)-py*math.sin(t),y=ry+px*math.sin(t)+py*math.cos(t),w=w,h=h,angle=r,extra=ex,lab=lab))
                x+=w;w=h=1.;x2=y2=w2=h2=0;d=False
            else:
                if 'r' in it:r=it['r']
                if 'rx' in it:rx=cx=it['rx'];x,y=cx,cy
                if 'ry' in it:ry=cy=it['ry'];x,y=cx,cy
                if 'a' in it:a=it['a']
                x+=it.get('x',0);y+=it.get('y',0)
                if it.get('w'):w=w2=it['w']
                if it.get('h'):h=h2=it['h']
                x2=it.get('x2',0) or x2;y2=it.get('y2',0) or y2;w2=it.get('w2',0) or w2;h2=it.get('h2',0) or h2
                if it.get('d'):d=True
                if it.get('g') is not None:g=it['g']
        y+=1;x=rx
    return out
def letra(lab):
    c={k:v for k,v in lab.items() if k<9}
    v=c[6] if 0 in c and 6 in c else c[7] if 1 in c and 7 in c else next(iter(c.values())) if len(c)==1 else None
    if v is not None:
        v=unicodedata.normalize('NFC',html.unescape(v))
        if len(v)==1:
            o=ord(v)
            if not(0x2190<=o<=0x21ff or 0x2300<=o<=0x23ff or 0x2b00<=o<=0x2bff or 0xe000<=o<=0xf8ff): 
                l=v.lower(); return ('text',l if len(l)==1 else v)
    return ('label',None) if lab else None
def teclado(f): return json.load(open(os.path.join(T,f),encoding='utf-8'))
def compara(ks,doc,que,tol=1e-5):
    g=doc['geometry']['keys']; ok(len(ks)==len(g),que,'n',len(ks),len(g))
    for i,(k,m) in enumerate(zip(ks,g)):
        dif=(m['angle']-k['angle'])%360
        ok(all(abs(k[c]-m[c])<tol for c in 'xywh') and min(dif,360-dif)<tol,que,i,k,m)
        a,b=k['extra'],m.get('extra'); ok((a is None)==(b is None) and (a is None or max(abs(p-q) for p,q in zip(a,b))<tol),que,'extra',a,b)
        if 'lab' in k:
            e=letra(k['lab']);v=doc['letters'].get(m['id'])
            ok((e is None)==(v is None) and (e is None or (e[0] in v and (e[1] is None or v['text']==e[1]))),que,'letra',k['lab'],v)
def ida_vuelta(f,que):
    d=teclado(f);r=z('export',f,'s.json','--overwrite');ok(r.returncode==0,que,'export',r.stderr)
    rows=json.load(open(T+'/s.json',encoding='utf-8'));ks=leer(rows)
    # el orden de exportacion es libre: se empareja por posicion
    pend=list(d['geometry']['keys']);o=[]
    for k in ks:
        m=min(pend,key=lambda m:abs(m['x']-k['x'])+abs(m['y']-k['y'])+abs(m['w']-k['w'])+abs(m['h']-k['h']));pend.remove(m);o.append(m)
    for k in ks:k.pop('lab')
    compara(ks,{'geometry':{'keys':o}},que+' vuelta',2e-6)
    for op in([],['--with-fingers']):
        r=z('export',f,'s.svg','--overwrite',*op);ok(r.returncode==0,que,'svg',r.stderr)
        s=open(T+'/s.svg',encoding='utf-8').read();e=ET.fromstring(s);vb=list(map(float,e.get('viewBox').split()))
        t=[]
        for k in d['geometry']['keys']:
            q=math.radians(k['angle'])
            for i in(-.5,.5):
                for j in(-.5,.5):t.append((k['x']+i*k['w']*math.cos(q)-j*k['h']*math.sin(q),k['y']+i*k['w']*math.sin(q)+j*k['h']*math.cos(q)))
        ancho=(max(p[0] for p in t)-min(p[0] for p in t)+.5)*54;alto=(max(p[1] for p in t)-min(p[1] for p in t)+.5)*54
        if not any(k.get('extra') for k in d['geometry']['keys']): ok(abs(vb[2]-ancho)<.2 and abs(vb[3]-alto)<.2,que,'viewBox',vb,ancho,alto)
        ok('<script' not in s and 'href' not in s,que,'svg externo')
# 1. fabrica
ES={'E00':'º',"E11":"'",'E12':'¡','D12':'+','C10':'ñ','C12':'ç','B00':'<','B10':'-'}
US={'E00':'`','E11':'-','E12':'=','D11':'[','D12':']','C10':';','C11':"'",'B10':'/'}
JP={'E11':'-','E12':'^','E13':'¥','D11':'@','D12':'[','C10':';','C11':':','B10':'/','B11':'\\'}
base={**{f'D{i+1:02d}':c for i,c in enumerate('qwertyuiop')},**{f'C{i+1:02d}':c for i,c in enumerate('asdfghjkl')},**{f'B{i+1:02d}':c for i,c in enumerate('zxcvbnm,.')},**{f'E{i:02d}':str(i%10) for i in range(1,11)}}
SP=dict(ansi='A03',iso='A03',jis='A04',ortho4x12='A06',corne='RT3',sofle='RT5',ferris='RT1',ergodox='RT1')
for p,sp in SP.items():
    for n,mapa,alt in(('spanish',ES,'ç'),('us',US,'\\'),('japanese',JP,']')):
        r=z('new',f'{p}.json','--preset',p,'--letters',n,'--overwrite');ok(r.returncode==0,p,n,r.stderr)
        d=teclado(f'{p}.json');tsv=list(csv.DictReader(open(f'{PR}/{p}.tsv',encoding='utf-8'),delimiter='\t',quoting=csv.QUOTE_NONE))
        ids=[t['id'] for t in tsv];ok([k['id'] for k in d['geometry']['keys']]==ids,p,'ids')
        for t,k in zip(tsv,d['geometry']['keys']):
            ok(all(float(t[c])==k[c] for c in('x','y','w','h','angle')) and bool(t['shared'])==k.get('shared_thumb',False),p,t,k)
            ok(d['fingering']['fingers'][t['id']]==t['finger'],p,t)
        e={i:c for i,c in {**base,**mapa,sp:' '}.items() if i in ids and not(p!='jis' and c in '¥\\')}
        a='C12' if n!='us' else 'D13';b='D13' if n!='us' else 'C12'
        if a in ids:e[a]=alt
        elif b in ids:e[b]=alt
        ok({i:v['text'] for i,v in d['letters'].items() if 'text' in v}==e,p,n,'letras')
        rest={t['finger']:t['id'] for t in tsv if t['rest']}
        if any(t['shared'] for t in tsv):rest['LT']=rest['RT']
        ok(d['fingering']['rest']==rest,p,'reposo',d['fingering']['rest'],rest)
    ida_vuelta(f'{p}.json',p)
# 2. KLE reales
if len(sys.argv)>3:
    L=json.load(open(sys.argv[3]));L=[(p['name'],p['data']) for p in L['presets']]
    for n,rows in L:
        ks=leer(rows)
        json.dump(rows,open(T+'/k.json','w'));r=z('import','k.json','i.json','--overwrite')
        if not ks: ok(r.returncode==4,n,'vacio',r.returncode);continue
        ok(r.returncode==0,n,r.stderr)
        if r.returncode==0:compara(ks,teclado('i.json'),n);ida_vuelta('i.json',n)
# 3. al azar
R=random.Random(10);q=lambda v:round(v*8)/8
for n in range(250):
    rows=[]
    for f in range(R.randint(1,6)):
        fila=[]
        for i in range(R.randint(1,7)):
            p={}
            if i==0 and R.random()<.4:
                for c in('r','rx','ry'):
                    if R.random()<.6:p[c]=R.choice([0,15,-30,12.5,90]) if c=='r' else q(R.uniform(-3,9))
            for c in('x','y'):
                if R.random()<.25:p[c]=q(R.uniform(-1,2))
            for c in('w','h'):
                if R.random()<.2:p[c]=q(R.uniform(.5,3))
            if R.random()<.08:p.update(w2=q(R.uniform(.5,3)),h2=1,x2=q(R.uniform(-1,1)))
            if R.random()<.05:p['d']=True
            if R.random()<.05:p['g']=R.random()<.5
            if R.random()<.15:p['a']=R.randint(0,7)
            if p:fila.append(p)
            fila.append(R.choice(['','Q','!\n1','Enter','ñ','\n\n@','a\nb\nc\nd','↑','ẞ','İ','<&>"','A\n\n\n\n\n\nx','é']))
        rows.append(fila)
    json.dump(rows,open(T+'/k.json','w'));r=z('import','k.json','i.json','--overwrite');ks=leer(rows)
    if not ks:ok(r.returncode==4,'azar vacio',r.returncode);continue
    ok(r.returncode==0,'azar',n,r.stderr,rows)
    if r.returncode==0:compara(ks,teclado('i.json'),f'azar{n}');ida_vuelta('i.json',f'azar{n}')
print('comprobaciones',hechos,'fallos',len(fallos))
sys.exit(bool(fallos))
