"""Oraculo de U11: rutas y metricas por expansion del texto, desde docs/ENCARGO-U11.md y METRICS 3.
Lee el archivo de teclado version 2. No usa conteos ni el codigo de ZKA."""
import json,unicodedata as U
from fractions import Fraction as Fr
NIV=['plain','shift','altgr','shift-altgr'];RANGO=dict(P=0,R=1,M=2,I=3,T=4)
MARCA={'´':'\u0301','`':'\u0300','¨':'\u0308','^':'\u0302','~':'\u0303','¸':'\u0327','ˇ':'\u030c','°':'\u030a','˘':'\u0306','˛':'\u0328','˙':'\u0307','˝':'\u030b','¯':'\u0304'}
def mayus(c):
    if len(c)!=1:return None
    m=c.upper();return m if len(m)==1 and m!=c else None
def minus(c):
    if len(c)!=1:return None
    m=c.lower();return m if len(m)==1 and m!=c else None
class Teclado:
    def __init__(s,doc,pulgar=None):
        s.orden=[k['id'] for k in doc['geometry']['keys']];s.pos={k:i for i,k in enumerate(s.orden)}
        s.dedo=dict(doc['fingering']['fingers']);s.comp=[k['id'] for k in doc['geometry']['keys'] if k.get('shared_thumb')]
        if pulgar:
            for k in s.comp:
                if k in s.dedo:s.dedo[k]={'LT':'RT','RT':'LT'}.get(s.dedo[k],s.dedo[k])
        s.fun={'shift':[],'altgr':[],'caps':[]};s.act={};s.texto={};s.muerta={}
        capas=[(None,doc['letters'])]+list(doc.get('layers',{}).items())
        for nc,(capa,mapa) in enumerate(capas):
            for k in s.orden:
                t=mapa.get(k)
                if not t:continue
                n=dict(t)
                for a,b in(('plain','shift'),('altgr','shift-altgr')):
                    if b not in n and n.get(a) and 'text' in n[a]:
                        m=mayus(n[a]['text'])
                        if m:n[b]={'text':m}
                for ni,x in n.items():
                    if not x:continue
                    sitio=(nc,NIV.index(ni),capa)
                    if 'text' in x:s.texto.setdefault(x['text'],[]).append((k,sitio))
                    elif 'dead' in x:s.muerta.setdefault(x['dead'],[]).append((k,sitio))
                    elif 'function' in x:
                        f=x['function']
                        if f=='enter':s.texto.setdefault('\n',[]).append((k,sitio))
                        elif f=='layer':s.act.setdefault(x['layer'],[]).append(k)
                        else:s.fun[f].append(k)
        for f in s.fun.values():f.sort(key=s.pos.get)
    def pulsa(s,k,sitio,modo):
        """[(teclas,preferidas,fallos de shift)] la mejor eleccion de mantenidas"""
        nc,ni,capa=sitio
        if k not in s.dedo:return None
        otra={'L':'R','R':'L'}[s.dedo[k][0]]
        grupos=[]
        if ni in(1,3):grupos.append((s.fun['shift'],dict(opposite=otra,left='L',right='R')[modo],True))
        if ni in(2,3):grupos.append((s.fun['altgr'],otra,False))
        if capa:grupos.append((s.act.get(capa,[]),otra,False))
        import itertools
        mejor=None
        for combo in itertools.product(*[g[0] for g in grupos]):
            if any(c not in s.dedo for c in combo):continue
            d=[s.dedo[c] for c in combo]+[s.dedo[k]]
            if len(set(d))<len(d) or len(set(combo)|{k})<len(d):continue
            pref=[s.dedo[c][0]==g[1] for c,g in zip(combo,grupos)]
            clave=tuple((not p,s.pos[c]) for c,p in zip(combo,pref))
            if mejor is None or clave<mejor[0]:
                mejor=(clave,list(combo)+[k],all(pref),sum(1 for p,g in zip(pref,grupos) if g[2] and not p))
        return mejor and mejor[1:]
    def ruta(s,g,modo,elegida={}):
        c=[]
        def une(lista,muertas,final):
            for k,sitio in lista:
                if elegida.get(g) not in(None,k):continue
                r=s.pulsa(k,sitio,modo)
                if not r:continue
                for mu in(muertas or [None]):
                    q=r
                    if mu:
                        m=s.pulsa(*mu,modo)
                        if not m:continue
                        q=(m[0]+r[0],m[1] and r[1],m[2]+r[2])
                    c.append(((len(q[0]),bool(mu),not q[1],s.pos[k],sitio[0],sitio[1])+((s.pos[mu[0]],mu[1][0],mu[1][1]) if mu else ()),q))
        une(s.texto.get(g,[]),None,g)
        d=U.normalize('NFD',g)
        if len(g)==1:
            for m,comb in MARCA.items():
                if m not in s.muerta:continue
                if len(d)>=2:
                    for b in {U.normalize('NFC',d[:-1])} if d[-1]==comb else ():
                        if len(b)==1:une(s.texto.get(b,[]),s.muerta[m],g)
                if g==m:une(s.texto.get(' ',[]),s.muerta[m],g)
        return min(c,key=lambda x:x[0])[1] if c else None
def expande(t,docs,modo,caps=False,ambito='text',elegida={}):
    """docs: lista de documentos (listas de grafemas). -> segmentos de pulsaciones, producidos, requeridos, fallos"""
    R={}
    def r(g):
        if g not in R:R[g]=t.ruta(g,modo,elegida)
        return R[g]
    cap=next((k for k in t.fun['caps'] if k in t.dedo),None) if caps else None
    def sin_shift(g):
        """ruta de la minuscula sin Shift"""
        q=minus(g)
        x=q and r(q)
        return x if x and not any(k in t.fun['shift'] for k in x[0]) else None
    seg=[];prod=req=fallos=0;faltan={};unicos=set();ups=set()
    for doc in docs:
        act=[]
        i=0
        while i<len(doc):
            g=doc[i];j=i
            if cap:
                while j<len(doc) and sin_shift(doc[j]):j+=1
            if j-i>=2:
                act.append(cap)
                for x in doc[i:j]:
                    z=sin_shift(x);act+=z[0];fallos+=z[2]
                    prod+=1;req+=1;unicos.add(x);ups.add(x)
                act.append(cap);i=j;continue
            i+=1
            if ambito=='alphabetic' and not U.category(g[0]).startswith(('L','Nl')):
                seg.append(act);act=[];continue
            req+=1;unicos.add(g);x=r(g)
            if not x:
                faltan[g]=faltan.get(g,0)+1;seg.append(act);act=[];continue
            prod+=1;ups.add(g);fallos+=x[2];act+=x[0]
        seg.append(act)
    return [s for s in seg if s],prod,req,fallos,faltan,len(ups),len(unicos)
def metricas(t,exp,pulgares='include'):
    seg,G,req,fallos,falt,up,un=exp;D=t.dedo;m={}
    A=[k for s in seg for k in s]
    def v(n,c,ventanas):return (sum(1 for w in ventanas if c(*[D[k] for k in w],*w)),len(ventanas))
    def win(n,quita):
        o=[]
        for s in seg:
            for i in range(len(s)-n+1):
                w=s[i:i+n]
                if not(quita and any(D[k][1]=='T' for k in w)):o.append(w)
        return o
    q=pulgares=='exclude';B,T=win(2,False),win(3,False);b,tt=win(2,q),win(3,q);r=lambda f:RANGO[f[1]]
    m['sfb']=v(2,lambda f,g,p,q:f==g and p!=q,B);m['skb']=v(2,lambda f,g,p,q:p==q,B)
    m['sfs1_same']=v(3,lambda f,g,h,p,q,s:f==h and p==s,T);m['sfs1_other']=v(3,lambda f,g,h,p,q,s:f==h and p!=s,T)
    m['alt']=v(2,lambda f,g,*_:f[0]!=g[0],b);m['same_hand']=v(2,lambda f,g,*_:f[0]==g[0],b)
    pu=lambda *f:any(x[1]=='T' for x in f)
    m['in2']=v(2,lambda f,g,*_:f[0]==g[0] and r(f)<r(g),b);m['out2']=v(2,lambda f,g,*_:f[0]==g[0] and r(f)>r(g),b)
    m['in2_thumb']=v(2,lambda f,g,*_:f[0]==g[0] and r(f)<r(g) and pu(f,g),b);m['out2_thumb']=v(2,lambda f,g,*_:f[0]==g[0] and r(f)>r(g) and pu(f,g),b)
    mano=lambda f,g,h:f[0]==g[0]==h[0]
    ent=lambda f,g,h,*_:mano(f,g,h) and r(f)<r(g)<r(h);sal=lambda f,g,h,*_:mano(f,g,h) and r(f)>r(g)>r(h)
    red=lambda f,g,h,*_:mano(f,g,h) and (r(g)-r(f))*(r(h)-r(g))<0
    m['in3']=v(3,ent,tt);m['out3']=v(3,sal,tt);m['redirect']=v(3,red,tt)
    m['in3_thumb']=v(3,lambda f,g,h,*_:ent(f,g,h) and pu(f,g,h),tt);m['out3_thumb']=v(3,lambda f,g,h,*_:sal(f,g,h) and pu(f,g,h),tt)
    m['redirect_thumb']=v(3,lambda f,g,h,*_:red(f,g,h) and pu(f,g,h),tt)
    m['weak_redirect']=v(3,lambda f,g,h,*_:red(f,g,h) and all(x[1] not in 'IT' for x in(f,g,h)),tt)
    m['alternate3']=v(3,lambda f,g,h,*_:f[0]!=g[0]!=h[0],tt);m['two_one']=v(3,lambda f,g,h,*_:f[0]==g[0]!=h[0],tt)
    m['one_two']=v(3,lambda f,g,h,*_:f[0]!=g[0]==h[0],tt);m['one_hand']=v(3,lambda f,g,h,*_:mano(f,g,h),tt)
    def cr(s):
        def c(f,g,h,*_):
            if f[0]==g[0]!=h[0]:a,b=f,g
            elif f[0]!=g[0]==h[0]:a,b=g,h
            else:return False
            return a!=b and (r(b)-r(a))*s>0
        return c
    m['community_in']=v(3,cr(1),tt);m['community_out']=v(3,cr(-1),tt)
    m['fingers']={d:sum(1 for k in A if D[k]==d) for d in('LP','LR','LM','LI','LT','RT','RI','RM','RR','RP')}
    m['keys']={k:A.count(k) for k in sorted(set(A))}
    m['activations']=len(A);m['graphemes']=G;m['required']=req;m['fallbacks']=fallos;m['unique']=(up,un);m['missing']=falt
    return m
def mayusculas(docs):
    n=ra=nr=0
    for d in docs:
        i=0
        while i<len(d):
            j=i
            while j<len(d) and minus(d[j]):j+=1
            n+=j-i
            if j-i>=2:ra+=j-i;nr+=1
            i=max(j,i+1)
    return n,ra,nr
