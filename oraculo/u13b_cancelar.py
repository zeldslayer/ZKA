import subprocess,json,time,hashlib,shutil,os,sys,random,tempfile
S,G=sys.argv[1],'/tmp/gr';D=tempfile.mkdtemp();P=D+'/p.zka';shutil.copy(G+'/zka-project.zka',P);h=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest() if os.path.exists(f) else None
p=subprocess.Popen([S,D+'/h'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def o(x):
    t=time.time();p.stdin.write((x if isinstance(x,str) else json.dumps(x))+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());return (time.time()-t)*1000,r
o({'project':P});o({'choose':dict(kind='corpus',name='g',version=1)});a=(h(P),os.stat(P).st_mtime_ns)
R=lambda**k:{'explore':dict(family='n3',**k)}
for n,q in [('primera',R()),('por patrón',R(column='pattern')),('buscar e',R(search='e')),('buscar es',R(search='es')),('ascendente',R(ascending=True)),('n2',{'explore':dict(family='n2')})]:
    o(q);t=o('"wait"')[0];f=o({'rows':[0,60]});g=o({'rows':[400000,400060]});print(f'{n}: {t:.0f} ms; filas {f[0]:.1f} y {g[0]:.1f} ms')
random.seed(1);mal=0;ts=[]
for i in range(14):
    nuevo=i%2;proy={'new':D+f'/n{i}.zka'} if nuevo else 'open'
    r=o({'import':dict(project=proy,sources=[G+'/g.txt']*3,unit=random.choice(['file','line']),into={'new':dict(name=f'c{i}')})})[1]
    if 'error' in r: print(r);break
    time.sleep(random.uniform(0,2.5));e=o('"progress"')[1]['ok'];o('"cancel"');t=o('"wait"')[0];ts.append(t);f=o('"progress"')[1]['ok']
    igual=(h(P),os.stat(P).st_mtime_ns)==a;resto=[x for x in os.listdir(D) if x not in('p.zka','h')]
    if f['state']!='cancelled' or not igual or resto: mal+=1;print('MAL',i,e['state'],f['state'],igual,resto)
print('cancelar: peor',round(max(ts)),'ms; fallos',mal)
print('memoria',open(f'/proc/{p.pid}/status').read().split('VmHWM:')[1].split('\n')[0].strip())
# matar a mitad
o({'import':dict(project='open',sources=[G+'/g.txt'],unit='file',into={'new':dict(name='k')})});time.sleep(1);p.kill();p.wait();print('matar: proyecto igual',h(P)==a[0],os.listdir(D))
