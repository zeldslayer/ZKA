"""u14b_igual.py VIEJA NUEVA: lo que ya escribia analyze sigue entero y en orden (columnas aparte); show y export, iguales."""
import sys,re,os,glob,subprocess,tempfile,itertools,hashlib
V,N=sys.argv[1:3];assert open(V,'rb').read()!=open(N,'rb').read(),'mismo programa'
D=tempfile.mkdtemp();os.chdir(D);E=dict(os.environ,ZKA_PROJECT=D+'/p.zka',ZKA_DATA=D+'/datos')
r=lambda b,*a:subprocess.run([b,*a],capture_output=True,text=True,env=E)
open('t.txt','w').write('El 12 de JULIO, a las 9:30,\n¿vendrá Íñigo?  «Sí» @casa €5 ÁRBOL\nab ba de ed be ex cw\n'*3)
r(V,'corpus','import','esp','t.txt');r(V,'corpus','text','dos','la casa de la ñ');r(V,'compose','mix','mez','esp=0.7','dos=0.3')
def L(s):
    s=re.sub(r'(?:El recorrido es una estimaci|Travel is an estimate)[^<]*','',re.sub(r'\s*\n\s*(?=[a-záéíóúñ])',' ',s) if '<html' in s else s)
    return [x for x in(re.sub('[ ─-]+',' ',x).strip() for x in re.split(r'\n|(?=<(?:tr|dt|dd|section|h2|p|li))',s)) if x and x not in('<li>','</li>','<li></li>')]
def sub(v,n):
    i=iter(L(n))
    for x in L(v):
        if not any(x==y for y in i):return x
n=mal=0
for f in sorted(glob.glob('/tmp/tecl/*.json')):
    for t,l,o in itertools.product(('esp','compose:mez'),('es','en'),('','--thumbs exclude','--shift left','--caps-lock','--lsb 1.25','--scope alphabetic','--decimals 6')):
        q=[]
        for b in(V,N):
            z=r(b,'--lang',l,'keyboard','analyze',f,t,*o.split(),'--report','r.html','--overwrite');q.append((z.returncode,z.stdout,open('r.html').read() if z.returncode==0 else '',z.stderr))
        n+=1;e=(q[0][0]!=q[1][0] and 'codigo') or sub(q[0][1],q[1][1]) or sub(q[0][2],q[1][2]) or(q[0][3]!=q[1][3] and q[1][3])
        if e:
            mal+=1
            if mal<6:print(os.path.basename(f),t,l,o,'->',repr(e)[:300])
    for a in(('keyboard','show',f),('keyboard','export',f,'x.svg','--with-fingers','--overwrite')):
        z=[(r(b,*a).stdout,open('x.svg').read() if 'export' in a else '') for b in(V,N)];n+=1
        if z[0]!=z[1]:mal+=1;print('DISTINTO',a)
print('salidas',n,'distintas',mal)
