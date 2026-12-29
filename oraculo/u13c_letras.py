"""Las distribuciones de `zka` contra las de Linux. u13c_letras.py ZKA"""
import sys,re,json,subprocess,tempfile,unicodedata,os
Z=sys.argv[1];A=os.path.dirname(os.path.abspath(__file__))+'/xkb/';D=tempfile.mkdtemp()
KS={}
for l in open('/usr/include/X11/keysymdef.h',encoding='utf-8'):
    m=re.match(r'#define XK_(\w+)\s+0x\w+\s*/\*[ (]*U\+([0-9A-F]{4,6})',l)
    if m: KS[m[1]]=chr(int(m[2],16))
DEAD=dict(acute='´',grave='`',diaeresis='¨',circumflex='^',tilde='~',cedilla='¸',caron='ˇ',abovering='°',breve='˘',ogonek='˛',abovedot='˙',doubleacute='˝',macron='¯')
def sym(s):
    if s.startswith('dead_'): return ('dead',DEAD.get(s[5:],'?'+s))
    if re.fullmatch(r'U[0-9A-Fa-f]{4,6}',s): return ('text',chr(int(s[1:],16)))
    if re.fullmatch(r'0x100[0-9a-fA-F]{4,5}',s): return ('text',chr(int(s,16)-0x1000000))
    if len(s)==1: return ('text',s)
    return ('text',KS[s]) if s in KS else None
FILA=dict(AE='E',AD='D',AC='C',AB='B')
def ident(k):
    if k=='TLDE':return 'E00'
    if k=='BKSL':return 'C12'
    if k=='LSGT':return 'B00'
    if k=='SPCE':return 'A03'
    if k[:2] in FILA and k[2:].isdigit(): return FILA[k[:2]]+k[2:]
def xkb(n):
    r={}
    s=open(A+n+'.xkb').read()
    for m in re.finditer(r'key\s*<(\w+)>\s*\{(.*?)\};',s,re.S):
        i=ident(m[1]);b=re.search(r'(?:symbols\[Group1\]=|^)\s*\[([^\]]*)\]',m[2].strip(),re.M)
        b=b and b[1]
        if i and b: r[i]=[sym(x.strip()) for x in b.split(',')]
    return r
def hecho(pres,let,size=None):
    f=f'{D}/{pres}-{let}-{size}.json'
    r=subprocess.run([Z,'keyboard','new',f,'--preset',pres,'--letters',let,*(['--size',size] if size else [])],capture_output=True,text=True)
    if r.returncode: return r,None
    return r,json.load(open(f))
NIV=['plain','shift','altgr','shift-altgr']
def lee(k,i):
    s=k['letters'].get(i,{});out=[]
    for n in NIV:
        v=s.get(n,'falta')
        if v=='falta':
            b=s.get({'shift':'plain','shift-altgr':'altgr'}.get(n,''),None)
            if b and 'text' in b and len(b['text'])==1 and len(b['text'].upper())==1 and b['text'].upper()!=b['text']: out.append(('text',b['text'].upper()));continue
            out.append(None)
        elif v is None: out.append(None)
        else: out.append(('dead',v['dead']) if 'dead' in v else ('text',v['text']) if 'text' in v else None)
    return out
if __name__=='__main__':
    C=[('iso','latam','latam'),('iso','uk','gb'),('iso','french','fr'),('iso','german','de'),('iso','italian','it'),('iso','portuguese','pt'),('abnt2','brazilian','br-abnt2'),('ansi','us-intl','us-intl'),
       ('ansi','dvorak','us-dvorak'),('iso','dvorak-es','es-dvorak'),('iso','dvorak-latam','latam-dvorak'),('ansi','colemak','us-colemak'),('iso','colemak-latam','latam-colemak'),('ansi','norman','us-norman'),('iso','spanish','es'),('ansi','us','us')]
    for p,l,x in C:
        r,k=hecho(p,l)
        if not k: print('==',p,l,'FALLA',r.returncode,r.stderr.strip()[:200]);continue
        X=xkb(x);dif=[];alt=[]
        for i,v in sorted(X.items()):
            j='D13' if i=='C12' and p=='ansi' else i
            if i=='B00' and p=='ansi': continue
            if i=='B11' and p!='abnt2': continue
            z=lee(k,j)
            for n in range(min(4,len(v))):
                a,b=v[n],z[n]
                if a!=b: (dif if n<2 else alt).append(f"{j}.{NIV[n]}: linux {a and a[0][0]+a[1]} zka {b and b[0][0]+b[1]}")
        print('==',p,l,len(X),'teclas; difieren',len(dif),dif);print('     AltGr difieren',len(alt),alt[:14])
