"""Los tamaños contra los planos de QMK, y las derivadas permutadas a mano. u13c_formas.py ZKA"""
import sys,json
sys.argv=[sys.argv[0],sys.argv[1]]
exec(open(__file__.replace('formas','letras')).read().split("if __name__")[0].replace("os.path.abspath(__file__)","'/home/claude/oraculo/x'"))
Q='/tmp/qmk/layouts/default/'
def caja(k): return (round(k['x']-k['w']/2,4),round(k['y']-k['h']/2,4),k['w'],k['h'])
def qmk(n,dy):
    L=list(json.load(open(Q+n+'/info.json'))['layouts'].values())[0]['layout']
    return sorted((round(k['x'],4),round(k['y']-dy,4),k.get('w',1),k.get('h',1)) for k in L)
for p,s,n,dy in [('ansi','60','60_ansi',0),('iso','60','60_iso',0),('abnt2','60','60_abnt2',0),('ansi','65','65_ansi',0),('iso','65','65_iso',0),('ansi','75','75_ansi',1),('iso','75','75_iso',1),('ansi','tkl','tkl_ansi',1.25),('iso','tkl','tkl_iso',1.25),('ansi','100','fullsize_ansi',1.25),('iso','100','fullsize_iso',1.25)]:
    r,k=hecho(p,'none',s)
    if not k: print(p,s,'FALLA',r.stderr);continue
    a=sorted(caja(x) for x in k['geometry']['keys']);b=qmk(n,dy)
    print(p,s,len(a),len(b),'IGUAL' if a==b else ('solo zka',set(a)-set(b),'solo qmk',set(b)-set(a)))
for p,s in [('abnt2','tkl'),('abnt2','100')]:
    r,k=hecho(p,'none',s);print(p,s,k and len(k['geometry']['keys']),r.stderr[:100])
for p,s in [('abnt2','65'),('abnt2','75'),('corne','tkl'),('jis','75')]:
    r,k=hecho(p,'none',s);print(p,s,'código',r.returncode,r.stderr.strip()[:160])
P={'norman':'qwdfkjurl;asetgyniohzxcvbpm,./','colemak':'qwfpgjluy;arstdhneiozxcvbkm,./','minimak-4':'qwdrkyuiopastfghjel;zxcvbnm,./','minimak-8':'qwdrkyuilpastfghneo;zxcvbjm,./','minimak-12':'qwdfkyuil;astrghneopzxcvbjm,./','qwpr':'qwprfyukl;asdtghnioezxcvbjm,./'}
ids=[f'{r}{i:02}' for r in 'DCB' for i in range(1,11)];qw='qwertyuiopasdfghjkl;zxcvbnm,./'
for base,suf,forma in [('us','','ansi'),('spanish','-es','iso'),('latam','-latam','iso')]:
    _,b=hecho(forma,base)
    for n,s in P.items():
        if n=='colemak' and not suf: continue
        r,k=hecho(forma,n+suf)
        if not k: print(n+suf,'FALLA',r.stderr);continue
        mal=[]
        todos=set(b['letters'])|set(k['letters'])
        for i in todos:
            de=ids[qw.index(s[ids.index(i)])] if i in ids else i
            if lee(k,i)!=lee(b,de): mal.append((i,lee(k,i),lee(b,de)))
        print(n+suf,'BIEN' if not mal else mal[:6])
