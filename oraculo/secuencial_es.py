"""Oráculo: expande el TEXTO completo, activación por activación. No usa conteos ni teclas.json."""
import sys,json,unicodedata as u
from collections import Counter
F={'LP':"º1qa<z",'LR':"2wsx",'LM':"3edc",'LI':"45rtfgvb",'RI':"67yuhjnm",'RM':"8ik,",'RR':"9ol.",'RP':"0'¡p`+ñ´ç-"}
dedo={k:f for f,ks in F.items() for k in ks}
SH=dict(zip("º1234567890'¡`+´<,.-",'ª!"·$%&/()=?¿^*¨>;:_')); AG={'º':'\\','1':'|','2':'@','3':'#','4':'~','6':'¬','e':'€','`':'[','+':']','´':'{','ç':'}'}
rango=dict(P=0,R=1,M=2,I=3,T=4)
def oraculo(lineas,pulgar):
    d=dict(dedo,shift_i='LP',shift_d='RP',altgr='RT',espacio=pulgar)
    sh=lambda k:['shift_d' if d[k][0]=='L' else 'shift_i',k]
    R={' ':['espacio']}
    for k in dedo:
        R[k]=[k]
        if k.isalpha() and k.upper()!=k: R[k.upper()]=sh(k)
    for k,c in SH.items(): R[c]=sh(k)
    for k,c in AG.items(): R[c]=['altgr',k]
    muerta={'\u0301':'´','\u0308':'¨','\u0302':'^','\u0300':'`'}
    M={m:R[c] for m,c in muerta.items()}
    for m,r in M.items():
        for v in 'aeiouAEIOU'+('yY' if m=='\u0301' else ''): R[u.normalize('NFC',v+m)]=r+R[v]
    for m,c in muerta.items(): R[c]=M[m]+['espacio']
    R['~']=['altgr','4','espacio']
    z=Counter(); tecla=Counter(); fin=Counter(); pares=Counter(); ina=Counter()
    for l in lineas:
        tramos=[[]]
        for g in u.normalize('NFC',l):
            assert not u.combining(g),hex(ord(g))
            z['N']+=1
            if g in R: z['G']+=1; tramos[-1]+=R[g]
            else: ina[g]+=1; tramos.append([])
        for s in tramos:
            for i,p in enumerate(s):
                z['A']+=1; tecla[p]+=1; fin[d[p]]+=1
                if i:
                    a=s[i-1]; z['B']+=1; x,y=d[a],d[p]
                    if a==p: z['skb']+=1
                    elif x==y: z['sfb']+=1; pares[a+' '+p]+=1
                    if x[0]!=y[0]: z['alt']+=1
                    else:
                        z['misma_mano']+=1; z['roll_dentro2']+=rango[x[1]]<rango[y[1]]; z['roll_fuera2']+=rango[x[1]]>rango[y[1]]
                if i>1:
                    z['T']+=1; a,b=s[i-2],s[i-1]
                    if d[a]==d[p]: z['sfs1_igual' if a==p else 'sfs1_distinto']+=1
                    if d[a][0]==d[b][0]==d[p][0]:
                        r=[rango[d[q][1]] for q in(a,b,p)]; z['redirect']+=(r[1]-r[0])*(r[2]-r[1])<0
    keys='N G A B T sfb skb alt misma_mano sfs1_igual sfs1_distinto roll_dentro2 roll_fuera2 redirect'.split()
    return {**{k:z[k] for k in keys},'por_tecla':dict(tecla),'por_dedo':dict(fin),'sfb_pares':dict(pares),'inaccesibles':dict(ina)}
def variantes(ruta):
    L=open(ruta,encoding='utf-8',newline='').read().replace('\r\n','\n').split('\n')
    return {'completo':L,'sin_inicio':[' '.join(l.split(' ')[2:]) for l in L]}
if __name__=='__main__':
    for t in ['de','ee','Ab','á','Él','a b','eoe','doe','sdf','fds','sfd','a«b','¨']:
        r=oraculo([t],'RT'); print(t,{k:v for k,v in r.items() if isinstance(v,int) and v})
    print('a b LT alt',oraculo(['a b'],'LT')['alt'])
    o={v:{p:oraculo(L,p) for p in('RT','LT')} for v,L in variantes(sys.argv[1]).items()}
    json.dump(o,open('/home/claude/oraculo/oraculo_es.json','w'))
    for v in o:
        r=o[v]['RT']; pc=lambda a,b:f'{100*a/b:.2f}%'
        print(v,{k:r[k] for k in list(r)[:14]}); print('  SFB',pc(r['sfb'],r['B']),'ALT RT',pc(r['alt'],r['B']),'ALT LT',pc(o[v]['LT']['alt'],o[v]['LT']['B']),'cob',pc(r['G'],r['N']),'KPG',r['A']/r['G'])
        print('  dedos',{k:pc(x,r['A']) for k,x in sorted(r['por_dedo'].items())}); print('  sfb',Counter(r['sfb_pares']).most_common(8)); print('  ina',Counter(r['inaccesibles']).most_common(8))
