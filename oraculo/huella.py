import hashlib,unicodedata as u,json
def base(s): return u.normalize('NFC',s.replace('\r\n','\n').replace('\r','\n'))
def ser(segs):
    b=b'KLS-FP'+(1).to_bytes(2,'big')+len(segs).to_bytes(8,'big')
    for s in segs:
        e=base(s).encode(); b+=len(e).to_bytes(8,'big')+e
    return b
def fp(segs): return hashlib.sha256(ser(segs)).digest()
def part(d,k): return int.from_bytes(d[:8],'big')%k
if __name__=='__main__':
    assert ser(['é']).hex()=='4b4c532d4650000100000000000000010000000000000002c3a9'
    for s in [[],[''],['',''],['é'],['ab','c'],['a','bc'],['abc'],['c','ab'],['a\nb'],['\ufeffa'],['\0'],['banana'],['ab'],['cd'],['👩‍👩‍👧'],['x'*200000]]:
        d=fp(s); r=json.dumps(s if len(str(s))<50 else ['x*200000'],ensure_ascii=True); print(f'| `{r}` | `{d.hex()}` | {part(d,256)} | {part(d,10)} |')
    assert fp(['e\u0301'])==fp(['é']) and fp(['a\r\nb'])==fp(['a\nb'])==fp(['a\rb'])
