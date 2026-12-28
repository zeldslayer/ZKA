"""Medidas de los teclados de fábrica. Uso: geometrias.py CARPETA_PCB DESTINO

CARPETA_PCB lleva los archivos de diseño originales con estos nombres:
  corne.kicad_pcb    foostan/crkbd 1747b26, pcbs/corne-cherry/hotswap/corne-cherry.kicad_pcb
  sofle.kicad_pcb    josefadamcik/SofleKeyboard fb294f7, Sofle_v2/PCB/SofleKeyboard.kicad_pcb
  ferris.kicad_pcb   pierrechevalier83/ferris abc96ad, 0.2/high/ferris.kicad_pcb
  ergodox.kicad_pcb  Ergodox-io/ErgoDox 15dacd6, ErgoDOX pcb/ErgoDOX.kicad_pcb
No forma parte del producto.
"""
import math
import re,sys
def sexp(t):
    out=[[]]
    for m in re.finditer(r'"((?:\\.|[^"\\])*)"|(\()|(\))|([^\s()"]+)',t):
        if m[2]: out.append([])
        elif m[3]: x=out.pop(); out[-1].append(x)
        else: out[-1].append(m[1] if m[1] is not None else m[4])
    return out[0][0]

P,D=sys.argv[1],sys.argv[2]
def huellas(f,pat):
    r=[]
    for e in sexp(open(f'{P}/{f}.kicad_pcb',encoding='utf-8').read()):
        if isinstance(e,list) and e and e[0] in('module','footprint') and re.search(pat,e[1]):
            at=[float(v) for v in next(x for x in e if isinstance(x,list) and x[0]=='at')[1:] if re.fullmatch(r'-?[\d.]+',v)]
            r.append((at[0],at[1],at[2] if len(at)>2 else 0.))
    return r
def cerca(ps,x,y): 
    p=min(ps,key=lambda p:math.hypot(p[0]-x,p[1]-y)); assert math.hypot(p[0]-x,p[1]-y)<.05,(p,x,y); return p
F={'1':'P','0':'P','2':'R','3':'M','4':'I','5':'I'}
def partido(nombre,u,cols,filas,pulgares,reposo,sep,inner=(),grande={},huecos=()):
    """Mitad derecha en mm; cols: x de la columna 06.. hacia fuera; filas: letra->[(col,x,y)]"""
    med=[]
    for fila,teclas in filas:
        for col,x,y in teclas:
            w=grande.get((fila,col),(1,1)); med.append((fila,col,x/u,y/u,*w,0.))
    for i,(x,y,a,w,h) in enumerate(pulgares,1): med.append(('T',i,x/u,y/u,w,h,a))
    x6=cols[0]/u; out=[]
    for fila,col,x,y,w,h,a in med:
        dx=x-x6+sep/2
        for s,lado in((1,'R'),(-1,'L')):
            if fila=='T': id=f'{lado}T{col}'; dedo=lado+'T'
            elif col=='in': id=f'{fila}{lado}'; dedo=lado+'I'
            else:
                n=col if s>0 else 11-col; id=f'{fila}{n:02d}'; m=min(11-col,5) ; dedo=lado+F[str(max(m,0))]
            out.append([id,s*dx,y,w,h,s*a,None,dedo])
    rep={'C01':1,'C02':1,'C03':1,'C04':1,'C07':1,'C08':1,'C09':1,'C10':1,f'LT{reposo}':1,f'RT{reposo}':1}
    guardar(nombre,out,rep)
def guardar(nombre,ks,rep,comp=()):
    mx=my=1e9
    for id,x,y,w,h,a,e,d in ks:
        t=math.radians(a)
        for i in(-1,1):
            for j in(-1,1):
                mx=min(mx,x+i*w/2*math.cos(t)-j*h/2*math.sin(t)); my=min(my,y+i*w/2*math.sin(t)+j*h/2*math.cos(t))
    n=lambda v:(f'{round(v,3):.3f}'.rstrip('0').rstrip('.') or '0').replace('-0','0') if abs(round(v,3))<.0005 else f'{round(v,3):.3f}'.rstrip('0').rstrip('.')
    ks=sorted(ks,key=lambda k:('EDCBA'.find(k[0][0]) if k[0][0] in 'EDCBA' else 9, k[1]))
    ids=[k[0] for k in ks]; assert len(set(ids))==len(ids),ids; assert set(rep)<=set(ids)
    with open(f'{D}/{nombre}.tsv','w',newline='\n') as f:
        f.write('id\tx\ty\tw\th\tangle\textra\tfinger\trest\tshared\n')
        for id,x,y,w,h,a,e,d in ks:
            f.write('\t'.join([id,n(x-mx),n(y-my),n(w),n(h),n(a),' '.join(map(n,e)) if e else '',d,'rest' if id in rep else '','shared' if id in comp else ''])+'\n')
    print(nombre,len(ks))
# --- Corne v4 (foostan/crkbd 1747b26), 19.05 mm
c=huellas('corne','keyswitch_cherrymx'); X=[33.338,52.388,71.438,90.488,109.538,128.588]; Y0=[-9.525,-11.906,-14.287,-11.906,-7.144,-7.144]
f=[(r,[(6+i,*cerca(c,x,y+19.05*k)[:2]) for i,(x,y) in enumerate(zip(X,Y0))]) for k,r in enumerate('DCB')]
t=[cerca(c,61.913,47.625),cerca(c,41.098,49.802),cerca(c,19.256,51.883)]
partido('corne',19.05,X,f,[(t[0][0],t[0][1],0,1,1),(t[1][0],t[1][1],-(t[1][2]+180),1,1),(t[2][0],t[2][1],-(t[2][2]-90),1,1.5)],3,3)
# --- Sofle v2 (josefadamcik fb294f7), 19 mm; mitad derecha
c=huellas('sofle','CherryMX_Hotswap'); X=[120.5,139.5,158.5,177.5,196.5,215.5]
f=[]
for k,r in enumerate('EDCB'):
    f.append((r,[(6+i,*sorted([p for p in c if abs(p[0]-x)<.2 and p[2]==0],key=lambda p:p[1])[k][:2]) for i,x in enumerate(X)]))
t=[cerca(c,*p) for p in((177.5,123.7),(158.5,121.2),(139.5,123.8),(117.6,128.4),(96.7,133.41))]
partido('sofle',19.,X,f,[(p[0],p[1],-p[2] if p[2]<90 else -(p[2]-270),1,1.5 if i==4 else 1) for i,p in enumerate(t)],5,4)
# --- Ferris 0.2 high (pierrechevalier83 abc96ad), 19 mm; sin columna exterior
c=huellas('ferris','^switches:MX'); X=[148.1,167.1,186.1,205.1,224.1]
f=[(r,[(6+i,*sorted([p for p in c if abs(p[0]-x)<.05 and p[2]==0],key=lambda p:p[1])[k][:2]) for i,x in enumerate(X)]) for k,r in enumerate('DCB')]
t=[cerca(c,158.1,89.01),cerca(c,138.3,97.21)]
partido('ferris',19.,X,f,[(p[0],p[1],-p[2],1,1) for p in t],1,3)
# --- ErgoDox (Ergodox-io 15dacd6), 19.05 mm
c=huellas('ergodox','MX_FLIP'); X=[91.44,110.49,129.54,148.59,167.64,191.452]
ys={'E':[65.1,63.828,62.23,63.828,67.005,67.005],'D':[84.148,82.878,81.28,82.878,86.053,86.053],'C':[103.198,101.928,100.33,101.928,105.103,105.103],'B':[122.248,120.978,119.38,120.978,124.153,124.153]}
f=[(r,[(6+i,*cerca(c,x,y)[:2]) for i,(x,y) in enumerate(zip(X,v))]) for r,v in ys.items()]
f.append(('A',[(7+i,*cerca(c,x,y)[:2]) for i,(x,y) in enumerate(zip([110.49,129.54,148.59,167.64,186.69],[140.028,138.43,140.028,143.203,143.203]))]))
for r,y in(('E',65.1),('D',88.91),('B',117.485)): f.append((r,[('in',*cerca(c,72.39,y)[:2])]))
g={(r,11):(1.5,1) for r in 'EDCB'}|{('D','in'):(1,1.5),('B','in'):(1,1.5)}
t=[(81.303,153.065,1,2),(64.038,161.117,1,2),(51.963,135.219,1,1),(34.699,143.269,1,1),(42.748,160.533,1,1),(50.8,177.8,1,1)]
partido('ergodox',19.05,X,f,[(*cerca(c,x,y)[:2],-25,w,h) for x,y,w,h in t],1,7.5,grande=g)
# --- Cuadricula 4x12
Fc=['LP','LP','LR','LM','LI','LI','RI','RI','RM','RR','RP','RP']; Fa=Fc[:4]+['LT','LT','RT','RT']+Fc[8:]
guardar('ortho4x12',[[f'{r}{i:02d}',i+.5,k+.5,1,1,0,None,(Fa if r=='A' else Fc)[i]] for k,r in enumerate('DCBA') for i in range(12)],{**dict.fromkeys(['C01','C02','C03','C04','C07','C08','C09','C10','A05','A06'],1)})
# --- Clasicos (bloque principal, 15 u)
def clasico(nombre,filas,esp,extra=()):
    ks=[]
    for k,(r,ini,ws) in enumerate(filas):
        x=0
        for i,w in enumerate(ws):
            id=ini[i] if isinstance(ini,list) else f'{r}{i:02d}'
            n=int(id[1:]); 
            if r=='A': d=None
            else: d=['LP','LP','LR','LM','LI','LI','RI','RI','RM','RR'][n] if n<10 else ('LP' if n==99 else 'RP')
            ks.append([id,x+w/2,k+.5,w,1,0,None,d]); x+=w
        assert abs(x-15)<1e-9 or (nombre!='ansi' and r in 'DC'),(nombre,r,x)
    for k in ks:
        if k[0][0]=='A':
            n=int(k[0][1:]); s=int(esp[1:]); k[7]='LP' if n<2 else 'LT' if n<s else 'RT' if n<=s+(2 if nombre=='jis' else 1) else 'RP'
    ks+=extra
    guardar(nombre,ks,dict.fromkeys(['C01','C02','C03','C04','C07','C08','C09','C10',esp],1),(esp,))
A=[1.25]*3+[6.25]+[1.25]*4; O=[1.]
ent=[['C13',14.375,2.,1.25,2,0,[-.25,0,1.5,1],'RP']]  # x2 y2 w2 h2, como KLE
shB=lambda n,b=():['B99',*b]+[f'B{i:02d}' for i in range(1,n+1)]
clasico('ansi',[('E',None,O*13+[2]),('D',None,[1.5]+O*12+[1.5]),('C',[f'C{i:02d}' for i in range(12)]+['C13'],[1.75]+O*11+[2.25]),('B',shB(11),[2.25]+O*10+[2.75]),('A',None,A)],'A03')
clasico('iso',[('E',None,O*13+[2]),('D',None,[1.5]+O*12),('C',None,[1.75]+O*12),('B',shB(11,['B00']),[1.25]+O*11+[2.75]),('A',None,A)],'A03',ent)
clasico('jis',[('E',None,O*15),('D',None,[1.5]+O*12),('C',None,[1.75]+O*12),('B',shB(12),[2.25]+O*11+[1.75]),('A',None,[1.25]*4+[3.75]+[1.25]*5)],'A04',ent)
