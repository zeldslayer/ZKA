"""Tabla, exportación e importación al azar: `serie` contra la consola. u13b_series.py SERIE ZKA REPO N [SEMILLA]"""
import json,os,random,re,shutil,subprocess,sys,tempfile
S,Z,repo,N=sys.argv[1],sys.argv[2],sys.argv[3],int(sys.argv[4]);random.seed(int(sys.argv[5]) if len(sys.argv)>5 else 1)
D=tempfile.mkdtemp();os.chdir(D);os.mkdir('z');Z=shutil.copy(Z,'z/zka');Z=os.path.abspath(Z);P=D+'/z/p.zka'
z=lambda*a,p=P:subprocess.run([Z,'--project',p,*a],capture_output=True,text=True)
AL='aaeeiosnrltñáÑ .,\n\tqxz\u200b«»"=;1é👨‍👩‍👧'
def texto(n): return ''.join(random.choice(AL) for _ in range(n))
for i in range(5): open(f't{i}.txt','w',newline='').write(texto(random.choice([30,400,3000]))+'\n'+texto(200))
open('o.txt','w').write(open(repo+'/tests/data/concordancia/orgullo.txt').read()[:200000])
open('e.csv','w').write("pattern;share_percent\ne;12,5\nt;9,1\na;11\n");open('malo.txt','wb').write(b'uno\ndos\n\ntr\xffes\n')
os.mkdir('dir');open('dir/b.txt','w').write('uno dos');open('dir/a.TXT','w').write('tres');open('dir/c.md','w').write('no')
z('corpus','import','a','t0.txt','t1.txt');z('corpus','import','b','o.txt','--lines');z('corpus','import','s','t2.txt','--families','n1+n2+n3+s1+s2');z('corpus','import','q','t3.txt','--remove','a')
z('compose','mix','m','a=0.3','b=0.7');z('compose','sum','u','a','b');z('stats','import','e','e.csv');z('stats','import','ec','e.csv','--complete')
T=[('corpus',n,n+'@1',n) for n in 'absq']+[('composite','m','compose:m@1','compose:m'),('composite','u','compose:u@1','compose:u'),('external','e','external:e@1','external:e'),('external','ec','external:ec@1','external:ec')]
tot=dict(tablas=0,filas=0,errores=0,comparadas=0,exportados=0,importados=0,fallos_import=0);mal=[]
def serie(L,h):
    r=subprocess.run([S,D+'/h'+h],input='\n'.join(x if isinstance(x,str) else json.dumps(x) for x in L),capture_output=True,text=True)
    A=[json.loads(l) for l in r.stdout.splitlines()]
    if len(A)!=len(L): mal.append(('líneas',L,r.stderr[-300:],r.stdout[-200:]))
    return A
def corta(l,n):
    p=re.split(r' {2,}',l.strip());return p
for k in range(N):
    kind,name,lab,cli=random.choice(T);fam=random.choice(['n1','n2','n2','n3','s1','s2']);dec=random.randint(0,8);asc=random.random()<.4;inv=random.random()<.15
    cmp_=random.choice(T) if random.random()<.35 else None
    n=int(fam[1]) if fam[0]=='n' else 2
    bus=random.choice(['','','a','ñ',' ','U+0020','\u200b',''.join(random.choice('aeosn ') for _ in range(n)),'qz'[:n]])
    g=[' '] if bus=='U+0020' else list(bus);col=random.choice(['pattern','difference'] if cmp_ else ['pattern','share','count','per_hundred'])
    op=['--family',fam,'--decimals',str(dec),'--limit','0']+(['--ascending'] if asc else [])+(['--invisible'] if inv else [])+(['--sort','pattern'] if col=='pattern' else [])
    if g: op+=['--pattern' if len(g)==n else '--contains',' '.join('U+%04X'%ord(c) for c in g)]
    if len(g)>1 and len(g)!=n: continue
    req=dict(family=fam,search=bus,invisible=inv,column=col,ascending=asc,decimals=dec)
    if cmp_: req['compare']=dict(kind=cmp_[0],name=cmp_[1],version=1)
    L=[{'project':P},{'choose':dict(kind=kind,name=name,version=1)},{'explore':req},'"wait"','"table"',{'rows':[0,10**7]}]
    ex=None
    if not cmp_ and random.random()<.5:
        f=random.choice(['csv','csv','tsv','html']);sep=random.choice([(';','.'),(';',','),(',','.')]);ex=(f,sep,random.random()<.5)
        L.append({'export_table':dict(path=D+f'/x{k}.{f}',options=dict(what='all' if ex[2] else 'view',format=f,separators=dict(list=sep[0],decimal=sep[1])))})
    A=serie(L,str(k%3));t=A[4].get('ok',{});F=A[5].get('ok')
    c=z('stats','compare',cli,cmp_[3],*op) if cmp_ else z('stats','show',cli,*op)
    if c.returncode:
        tot['errores']+=1
        if t.get('state') not in('error',) : mal.append(('error',op,cli,c.stderr,t.get('state')))
        continue
    tot['tablas']+=1;tot['comparadas']+=bool(cmp_)
    ls=c.stdout.splitlines();i=next(i for i,l in enumerate(ls) if l.startswith('patrón'))
    esp=[corta(l,0) for l in ls[i+1:]];ob=[[x['pattern'],*x['cells']] for x in F]
    norm=lambda R:[[c.replace('−','-').strip() for c in r] for r in R]
    if norm(esp)!=norm(ob):
        j=next((j for j,(x,y) in enumerate(zip(norm(esp),norm(ob))) if x!=y),None);mal.append(('filas',cli,cmp_ and cmp_[3],op,len(esp),len(ob),j,j is not None and (esp[j],ob[j]),c.stderr[:80]))
    if t['total']!=len(esp): mal.append(('total',t['total'],len(esp)))
    tot['filas']+=len(esp)
    if ex:
        f,sep,todo=ex;o=['stats','export',cli,D+f'/y{k}.{f}','--limit','0','--decimals',str(dec)]
        if not todo: o+=[x for x in op if x not in('--limit','0')] if dec else [x for i,x in enumerate(op) if not(x=='--limit' or op[i-1]=='--limit')]
        if not todo: o=['stats','export',cli,D+f'/y{k}.{f}',*op]
        if f=='csv': o+=['--delimiter','semicolon' if sep[0]==';' else 'comma']+(['--decimal-separator','point' if sep[1]=='.' else 'comma'] if sep[0]==';' else [])
        r=z(*o);a,b=f'{D}/x{k}.{f}',f'{D}/y{k}.{f}'
        if r.returncode or not os.path.exists(a): mal.append(('export',o,r.stderr[:200],A[6]));continue
        tot['exportados']+=1;x,y=open(a,'rb').read(),open(b,'rb').read()
        if x!=y: 
            j=next((j for j in range(min(len(x),len(y))) if x[j]!=y[j]),min(len(x),len(y)));mal.append(('archivo',f,sep,todo,o[4:],x[max(0,j-60):j+60],y[max(0,j-60):j+60]))
if '--sin-importar' not in sys.argv:
  for k in range(max(4,N//4)):
    a,b=f'{D}/ia{k}.zka',f'{D}/ib{k}.zka';shutil.copy(P,a);shutil.copy(P,b)
    fu=random.sample([f't{i}.txt' for i in range(5)]+['dir','o.txt','malo.txt'],random.randint(1,3));li=random.random()<.5;rep=random.random()<.3;ad=random.random()<.4;nm=random.choice(['a','b','s','q']) if ad else random.choice(['nuevo','ñandú','a'])
    antes=open(a,'rb').read()
    into={'add':dict(name=nm,version=1)} if ad else {'new':dict(name=nm)}
    R=serie([{'project':a},{'import':dict(project='open',sources=[D+'/'+f for f in fu],unit='line' if li else 'file',into=into,replace_invalid=rep)},'"wait"','"progress"'],'i')
    c=z('corpus','add' if ad else 'import',nm,*[D+'/'+f for f in fu],*(['--lines'] if li else []),*(['--replace-invalid'] if rep else []),p=b)
    pr=R[-1].get('ok') or {}
    if c.returncode:
        tot['fallos_import']+=1
        if pr.get('state')=='done': mal.append(('import debía fallar',fu,li,c.stderr,pr))
        if open(a,'rb').read()!=antes: mal.append(('tocado al fallar',fu))
        continue
    if pr.get('state')!='done': mal.append(('import',R[1],pr,fu,nm,ad));continue
    tot['importados']+=1
    for q in (['corpus','list'],['profile','show',nm],['stats','show',nm,'--family','n2','--limit','0'],['stats','show',nm,'--family','n1','--limit','0'],['project','verify']):
        x,y=z(*q,p=a),z(*q,p=b)
        if (x.stdout.replace(a,''),x.returncode)!=(y.stdout.replace(b,''),y.returncode): mal.append(('import distinto',q,fu,x.stdout[:200],y.stdout[:200]))
    z('profile','export',nm,D+f'/ja{k}.json','--with-fingerprints',p=a);z('profile','export',nm,D+f'/jb{k}.json','--with-fingerprints',p=b)
    if open(D+f'/ja{k}.json').read()!=open(D+f'/jb{k}.json').read(): mal.append(('perfil distinto',fu))
print(tot,'FALLOS',len(mal));[print(str(m)[:700]) for m in mal[:10]]
