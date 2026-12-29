"""Matar al publicar y recuperar: `serie` y la consola. u13b_matar.py SERIE ZKA N"""
import sys,subprocess,json,time,shutil,os,random,tempfile,signal
S,Z,N=sys.argv[1],sys.argv[2],int(sys.argv[3]);random.seed(5);D=tempfile.mkdtemp()
def zka(*a,p): r=subprocess.run([Z,'--project',p,*a],capture_output=True,text=True);return r.returncode,r.stdout
def serie(ordenes):
    r=subprocess.run([S,tempfile.mkdtemp()],input=''.join((x if isinstance(x,str) and x[0]=='"' else json.dumps(x))+'\n' for x in ordenes),capture_output=True,text=True)
    return [json.loads(l) for l in r.stdout.splitlines()]
w=lambda n,k:open(f'{D}/{n}','w').write(''.join(random.choice('abcdefghijklmnñopqrstuvwxyzáéíóú .,;0123456789ABCDEFGH') for _ in range(k)))
w('a.txt',3000000);w('b.txt',4000000);P0=D+'/base.zka'
r=serie([{'import':dict(project={'new':P0},sources=[D+'/a.txt'],unit='file',into={'new':dict(name='viejo')})},'"wait"','"progress"']);print(r[-1]['ok']['state'],zka('corpus','list',p=P0))
base=zka('corpus','list',p=P0)[1];cuenta={};mal=0
for i in range(N):
    P=f'{D}/p.zka'
    for f in os.listdir(D):
        if f.startswith('p.zka') or f.startswith('.zka'): (shutil.rmtree if os.path.isdir(D+'/'+f) else os.remove)(D+'/'+f)
    shutil.copy(P0,P);h=tempfile.mkdtemp()
    p=subprocess.Popen([S,h],stdin=subprocess.PIPE,stdout=subprocess.DEVNULL,text=True)
    p.stdin.write(json.dumps({'import':dict(project={'existing':P},sources=[D+'/b.txt'],unit='file',into={'new':dict(name='nuevo')})})+'\n');p.stdin.flush()
    t=time.time()
    while not os.path.exists(P+'-journal') and time.time()-t<20 and p.poll() is None: time.sleep(.0005)
    if i%4:
        s=os.stat(P)[6:9];t=time.time()
        while os.stat(P)[6:9]==s and time.time()-t<10 and p.poll() is None and os.path.exists(P+'-journal'): pass
        time.sleep(random.choice([0,0,random.uniform(0,.004)]))
    else: time.sleep(random.choice([0,random.uniform(0,.02),random.uniform(0,.1)]));p.send_signal(signal.SIGKILL);p.wait()
    antes=open(P,'rb').read();j=os.path.exists(P+'-journal')
    a=serie([{'project':P}])[0]
    if 'error' in a:
        e=a['error'];clase=e['kind'];ok=clase=='interrupted' and 'journal' in e['message'] and open(P,'rb').read()==antes
        b=serie([{'recover_project':P},{'project':P}]);ok&=all('error' not in x for x in b)
        if not ok: print(a,b)
    else: clase='abre';ok=True
    v=zka('project','verify',p=P)[0];l=zka('corpus','list',p=P)[1];ok&=v==0 and (l==base or ('nuevo' in l and 'viejo' in l))
    x=(clase,j,'antes' if l==base else 'después');cuenta[x]=cuenta.get(x,0)+1
    if not ok: mal+=1;print('MAL',i,x,v,l)
print(cuenta,'fallos',mal);shutil.rmtree(D)
