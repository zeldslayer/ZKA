"""Estadística, importación y exportación, byte a byte entre dos zka: u13b_igual.py VIEJO NUEVO REPO [-v]"""
import collections,itertools,os,shutil,subprocess,sys,tempfile
viejo,nuevo,repo=map(os.path.abspath,sys.argv[1:4])
def correr(b,d):
    log=[]
    def z(*a,entrada=None):
        r=subprocess.run([b,*a],cwd=d,capture_output=True,timeout=900,input=entrada);log.append((a,r.returncode,r.stdout,r.stderr));return r
    W=lambda n,t,e='utf-8':open(os.path.join(d,n),'wb').write(t if isinstance(t,bytes) else t.encode(e))
    W('a.txt',"El pingüino bebió whisky.\nÑandú\tcaf\u00e9 cafe\u0301 \u200b 👨‍👩‍👧 «=SUMA(1)» \"x\";y,z\n"*7);W('b.txt',"abc abc\r\nabd\rxyz\n\n\n  \nfin")
    W('u16.txt',b'\xff\xfe'+"hola ñandú\nadiós".encode('utf-16-le'));W('be.txt',b'\xfe\xff'+"hola".encode('utf-16-be'));W('w.txt',"señor café €".encode('cp1252'))
    W('malo.txt',b"uno\ndos\n\ntr\xffes\ncuatro\n");W('vacio.txt',b'');W('salto.txt',b'\n')
    os.mkdir(d+'/dir');W('dir/2.txt','dos dos');W('dir/1.TXT','uno uno');W('dir/no.md','nada');os.mkdir(d+'/dir/sub');W('dir/sub/3.txt','tres');os.mkdir(d+'/sin')
    W('ext.csv',"pattern;share_percent\ne;12,5\nt;9,1\na;11\n");W('cnt.csv',"pattern,count\nel,5\nla,7\n");W('mal.csv',"x,y\n1\n")
    shutil.copy(repo+'/tests/data/concordancia/orgullo.txt',d)
    z('corpus','list')
    for a in (['a','a.txt'],['b','b.txt'],['bl','b.txt','--lines'],['o','orgullo.txt'],['ol','orgullo.txt','--lines'],['u16','u16.txt'],['be','be.txt'],['w','w.txt'],['w2','w.txt','--encoding','windows-1252'],['wr','w.txt','--replace-invalid'],
        ['malo','malo.txt'],['malol','malo.txt','--lines'],['malor','malo.txt','--lines','--replace-invalid'],['vacio','vacio.txt'],['salto','salto.txt'],['saltol','salto.txt','--lines'],['dir','dir'],['varios','a.txt','dir','b.txt'],['sin','sin'],['no','nohay.txt'],
        ['mezclado','b.txt','malo.txt','--lines'],['s3','a.txt','--families','n1+n2+n3+s1+s2+s3'],['n1','a.txt','--families','n1'],['quita','a.txt','--remove',' ','--boundary','.'],['k','ol','--partitions','8'],['k','orgullo.txt','--lines','--partitions','8'],['sh','a.txt','--no-fingerprints'],
        ['tope','a.txt','--max-patterns','3'],['a','a.txt'],['a','b.txt','--new-version'],['compose:x','a.txt'],['x@1','a.txt'],['','a.txt'],['raro','a.txt','--lines','--encoding','utf-16le'],['f','a.txt','--families','n9'],['f','a.txt','--partitions','0']):
        for l in ([],['--lang','en']) if a[0] in('malo','malol','mezclado','no','sin','w','a','tope') else ([],): z(*l,'corpus','import',*a)
    for a in (['b','a.txt'],['b','a.txt','dir'],['bl','malo.txt','--lines'],['bl','b.txt','--lines'],['nada','a.txt'],['quita','b.txt'],['b@1','a.txt'],['sh','b.txt']): z('corpus','add',*a)
    z('corpus','text','t','Hola Ñ');z('corpus','text','t','x','--new-version');z('corpus','strip-fingerprints','b')
    z('stats','import','ext','ext.csv');z('stats','import','extc','ext.csv','--complete','--source','inventada');z('stats','import','cnt','cnt.csv','--values','counts','--family','n2','--total','50');z('stats','import','mal','mal.csv')
    z('compose','mix','mz','a=70','o=30');z('compose','sum','sm','a','b');z('compose','mix','mr','a=1','quita=1','--allow-different-rules');z('compose','mix','mf','a=1','n1=1')
    for l in ([],['--lang','en']):
        for g in ('corpus','compose','stats'): z(*l,g,'list')
        z(*l,'project','info');z(*l,'project','verify')
    O=['a','a@1','b','bl','o','ol','s3','n1','quita','salto','compose:mz','compose:sm','compose:mr','compose:mf','external:ext','external:extc','external:cnt','nada']
    Q=[[],['--limit','0'],['--family','n2','--limit','7','--offset','3'],['--family','n3','--sort','pattern'],['--family','s1','--ascending'],['--family','s2'],['--pattern','a'],['--pattern','U+0020'],['--family','n2','--pattern','qz'],['--contains','a','--family','n3'],['--invisible','--family','n2'],
       ['--decimals','0'],['--decimals','3','--decimal-separator','point'],['--plain','--family','n2'],['--sort','x'],['--family','q'],['--pattern','abcd'],['--limit','5','--ascending']]
    n=0
    for o in O:
        for i,q in enumerate(Q):
            for l in ([],['--lang','en']):
                if l and i%3: continue
                n+=1;z(*l,'stats','show',o,*q)
                q2=['difference' if x=='share' else x for x in q];z(*l,'stats','compare',o,O[(i*5+n)%len(O)],*q2)
                if i in(0,2,3,6,8,9,10,12,17):
                    z(*l,'stats','export',o,f'e{n}.csv',*q);z(*l,'stats','export',o,f'e{n}.tsv',*[x for x in q if x not in('--decimal-separator','point')])
                    z(*l,'stats','export',o,f'e{n}.html',*q);z(*l,'stats','export',o,f'p{n}.csv','--delimiter','semicolon',*q)
                    if i==9: z(*l,'stats','export',o,f'l{n}.csv','--literal',*q);z('stats','export',o,f'l{n}.csv','--literal',*q);z('stats','export',o,f'l{n}.csv','--overwrite')
        z('profile','show',o);z('--lang','en','profile','show',o,'--folds','3');z('profile','compare',o,'a');z('profile','export',o,f'pf{n}.json');z('profile','export',o,f'pg{n}.json','--with-fingerprints')
        z('--project','otro.zka','profile','import',f'pf{n}.json')
    z('stats','export','a','x.pdf');z('stats','export','a','nohay/x.csv');z('stats','export','a','x.html','--literal');z('stats','export','a','x.csv','--decimal-separator','comma');z('stats','export','a','x.tsv','--decimal-separator','comma')
    z('--project','p.zka','corpus','text','q','hola');z('--project','p.zka','stats','export','q','p.zka','--format','csv','--overwrite');z('--project','p.zka','stats','export','q','p.zka-wal','--format','csv')
    z('project','backup','c.zka');z('project','export','r.zip');z('--project','rr.zka','project','import','r.zip');z('--project','rr.zka','corpus','list');z('--project','a.txt','corpus','list')
    os.symlink(d+'/a.txt',d+'/enl.csv');z('stats','export','a','enl.csv','--overwrite');z('keyboard','new','k.json','--preset','iso');z('keyboard','export','k.json','k.svg');z('keyboard','export','k.json','k.svg');z('keyboard','export','k.json','p.zka','--overwrite')
    for k in(['finger','k.json','C01','LT','--rest'],['finger','k.json','A03','LT','--shared-thumb'],['finger','k.json','C01','--clear'],['finger','k.json','ZZ','LI']): z('keyboard',*k)
    f={}
    for r,_,ns in os.walk(d):
        for x in sorted(ns):
            if x.endswith(('.csv','.tsv','.html','.json','.svg','.txt')): f[os.path.relpath(os.path.join(r,x),d)]=open(os.path.join(r,x),'rb').read()
    f['restos']=str(sorted(x for x in os.listdir(d) if x.startswith('.'))).encode()
    return log,f
R=[]
for b in(viejo,nuevo):
    d=tempfile.mkdtemp();s=d+'/zona';os.mkdir(s);R.append((correr(shutil.copy(b,d+'/zka'),s),d))
(a,fa),(b,fb)=R[0][0],R[1][0];mal=0
q=lambda t,i:t.replace(R[i][1].encode(),b'D')
for x,y in zip(a,b):
    if (x[1],q(x[2],0),q(x[3],0))!=(y[1],q(y[2],1),q(y[3],1)):
        mal+=1
        if mal<8: print('DIFIERE',x[0],x[1],y[1],x[2][:200],y[2][:200],x[3][:200],y[3][:200])
df=[f for f in fa.keys()|fb.keys() if q(fa.get(f,b'-'),0)!=q(fb.get(f,b'-'),1)]
if '-v' in sys.argv: [print(k,v) for k,v in collections.Counter((x[1],' '.join(x[0][:2]),x[3].decode()[:80]) for x in a if x[1]).most_common(60)]
print('órdenes',len(a),dict(collections.Counter(x[1] for x in a)),'distintas',mal,'| archivos',len(fa),'distintos',len(df),df[:6]);sys.exit(bool(mal or df))
