# Decodificador independiente del bloque v1: devuelve (total, {tupla: conteo}); falla si no es canónico.
def leb(b,i):
    n=s=0; ini=i
    while True:
        x=b[i]; i+=1; n|=(x&127)<<s; s+=7
        if x<128: break
    assert n<2**64 and (x or i-ini==1),'LEB128'
    return n,i
def bloque(b,n,g):
    out={}; i=0; p=0; ant=None
    while i<len(b):
        d,i=leb(b,i); p+=d; t=[p]
        for _ in range(n-1): v,i=leb(b,i); t.append(v)
        c,i=leb(b,i); t=tuple(t)
        assert all(x<g for x in t) and c>0 and (ant is None or t>ant); ant=t; out[t]=c
    return sum(out.values()),out
if __name__=='__main__':
    assert bloque(bytes.fromhex('000301010102'),1,3)==(6,{(0,):3,(1,):1,(2,):2})
    assert bloque(bytes.fromhex('000202010001010002'),2,3)==(5,{(0,2):2,(1,0):1,(2,0):2})
    assert bloque(bytes.fromhex('000200020100020101000201'),3,3)==(4,{(0,2,0):2,(1,0,2):1,(2,0,2):1}); print('ok')
