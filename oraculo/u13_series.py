"""Series al azar: zka-editor (ejemplo `serie`) contra la consola aceptada. u13_series.py SERIE ZKA REPO N"""
import json,os,random,re,shutil,subprocess,sys,tempfile
S,Z,repo,N=sys.argv[1],sys.argv[2],sys.argv[3],int(sys.argv[4])
P=['ansi','iso','jis','corne','sofle','ferris','ergodox','ortho4x12'];LV=['plain','shift','altgr','shift-altgr']
D=tempfile.mkdtemp();Z=shutil.copy(Z,D+'/zka');os.chdir(D)
open('t.txt','w').write("La OTAN y la ONU firmaron en ESPAÑA. ¿Qué pingüino? €5 [ok]\n- El niño comió «pan» rápidamente.\n"*20)
shutil.copy(repo+'/tests/data/concordancia/orgullo.txt','o.txt')
z=lambda*a:subprocess.run([Z,*a],capture_output=True,text=True)
for n in('t','o'): z('corpus','import',n,n+'.txt')
z('compose','mix','m','t=0.4','o=0.6')
T=[('corpus','t','t'),('corpus','o','o'),('composite','m','compose:m')]
random.seed(int(sys.argv[5]) if len(sys.argv)>5 else 1)
tot=dict(cambios=0,rechazos=0,teclados=0,cifras=0,dif=0);mal=[]
FN={'SFB':'sfb'}
def num(s): return None if s is None else s
for serie in range(N):
    p=random.choice(P);k=f'k{serie}.json';z('keyboard','new',k,'--preset',p)
    shutil.copy(k,'orig_'+k)
    ids=[x['id'] for x in json.load(open(k))['geometry']['keys']] if 'geometry' in json.load(open(k)) else None
    if ids is None: j=json.load(open(k));ids=[x['id'] for x in j['keys']]
    kind,name,cli=random.choice(T)
    op={'scope':random.choice(['text','alphabetic']),'thumbs':random.choice(['include','exclude']),'shift':random.choice(['opposite','left','right']),'caps_lock':random.random()<.2}
    L=[{'open':{'file':D+'/orig_'+k}},{'project':D+'/zka-project.zka'},{'choose':{'kind':kind,'name':name,'version':1}},{'options':op}]
    esp=[None]*4;hist=[open(k).read()]
    lay=[None,'num']
    for _ in range(random.randint(1,14)):
        a,b=random.choice(ids),random.choice(ids);l=random.choice([None,None,None]+lay);v=random.choice(LV);la=['--layer',l] if l else []
        q=random.choice(['swap','swap1','text','text','clear','dead','fun','hold','label','finger','undo'])
        if q=='undo':
            L.append('undo');esp.append(('undo',len(hist)>1))
            if len(hist)>1: hist.pop();open(k,'w').write(hist[-1])
            continue
        t=random.choice('abcñÑé€ß.«1')
        c={'swap':({'swap':dict(one=a,other=b,layer=l)},['swap',k,a,b,*la]),'swap1':({'swap':dict(one=a,other=b,layer=l,only=v)},['swap',k,a,b,'--level',v,*la]),
         'text':({'set_text':dict(key=a,layer=l,level=v,text=t)},['set',k,a,t,'--level',v,*la]),'clear':({'clear':dict(key=a,layer=l,level=v)},['set',k,a,'--clear','--level',v,*la]),
         'dead':({'set_dead':dict(key=a,layer=l,level=v,mark='´')},['set',k,a,'--dead','´','--level',v,*la]),
         'fun':(lambda f:({'set_function':dict(key=a,layer=l,level=v,function=f)},['set',k,a,'--function',f,'--level',v,*la]))(random.choice(['shift','altgr','caps','enter'])),
         'hold':({'set_function':dict(key=a,layer=None,level='plain',function={'layer':'num'})},['set',k,a,'--hold-layer','num']),
         'label':({'set_label':dict(key=a,layer=l,level=v,label='Fn x')},['set',k,a,'--label','Fn x','--level',v,*la]),
         'finger':(lambda f:({'set_finger':dict(key=a,finger=f)},['finger',k,a,f]))(random.choice(['LP','LI','RT','RM']))}[q]
        r=z('keyboard',*c[1]);d=open(k).read()
        L.append({'edit':c[0]});esp.append(('edit',r.returncode==0,c[1],r.stderr));tot['cambios']+=1
        if r.returncode==0 and d!=hist[-1]: hist.append(d)
    out=D+f'/s{serie}.json';L+=['results',{'save_as':{'path':out}},'results']
    r=subprocess.run([S,D+f'/h{serie}'],input='\n'.join(json.dumps(x) if x!='undo' else '"undo"' for x in L),capture_output=True,text=True)
    A=[json.loads(x) for x in r.stdout.splitlines()]
    if len(A)!=len(L): mal.append((serie,'líneas',len(A),len(L),r.stderr[-300:]));continue
    for x,e,y in zip(L,esp,A):
        if e and e[0]=='edit':
            tot['rechazos']+=not e[1]
            if e[1]!=('ok' in y): mal.append((serie,p,e,y))
        if e and e[0]=='undo' and y.get('ok')!=e[1]: mal.append((serie,'undo',y,e))
    sin=lambda s:{a:b for a,b in json.loads(s).items()}
    if not os.path.exists(out): mal.append((serie,'no guarda',A[-2]));continue
    tot['teclados']+=1
    if sin(open(out).read())!=sin(open(k).read()): mal.append((serie,p,'teclado distinto',L));continue
    ar=[k,cli,'--scope',op['scope'],'--thumbs',op['thumbs'],'--shift',op['shift'],'--decimals','2']+(['--caps-lock'] if op['caps_lock'] else [])
    c=z('keyboard','analyze',*ar);R=A[-3]['ok']
    if c.returncode: 
        if R['state']!='error': mal.append((serie,'error',c.stderr,R['state']))
        continue
    if R['state'] !='current': tot.setdefault('estados',{}).setdefault(R['state'],0);tot['estados'][R['state']]+=1
    # lo de antes, con el teclado abierto al principio
    open('a.json','w').write(hist[0]);c0=z('keyboard','analyze','a.json',*ar[1:])
    fila=lambda t,n:next((re.split(r'  +',l.strip()) for l in t.splitlines() if l.startswith(n)),None)
    for F in R['main']+R['fingers']+R['hands']:
        n={'Cobertura':'Grafemas escritos'}.get(F['name'],F['name'])
        if n.startswith('Mano '): n+=', sin pulgares' if op['thumbs']=='exclude' else ', con pulgar'
        f=fila(c.stdout,n)
        if not f: mal.append((serie,'sin fila',n));continue
        tot['cifras']+=1
        # la columna que lleva el porcentaje
        pc=[x for x in f[1:] if '%' in x or x in('no disponible','indefinido')]
        if F['value'] not in f[1:]: mal.append((serie,p,n,F['value'],f))
        g=fila(c0.stdout,n) if c0.returncode==0 else None
        if g and F['delta'] and pc and re.match(r'^[\d,]+ %$',F['value']):
            h=[x for x in g[1:] if '%' in x]
            if h and re.match(r'^[\d,]+ %$',h[0]):
                x=float(F['value'][:-2].replace(',','.'))-float(h[0][:-2].replace(',','.'))
                y=float(re.sub(r'[^\d,.\-−+]','',F['delta']).replace('−','-').replace(',','.'));tot['dif']+=1
                if abs(x-y)>.0101: mal.append((serie,'dif',n,F['value'],h,F['delta']))
    # tras guardar, la diferencia es cero
    for F in A[-1]['ok']['main']:
        if F['delta'] and re.search('[1-9]',F['delta']): mal.append((serie,'dif tras guardar',F))
print(tot,'FALLOS',len(mal));[print(x) for x in mal[:12]]
