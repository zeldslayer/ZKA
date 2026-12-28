import hashlib,json,struct,sys
from decimal import Decimal
def n(v): return struct.pack(">Q",v)
def t(s): b=s.encode();return n(len(b))+b
def dig(e,uni):
    o=t("ZKA-EXTERNAL/1")+t(uni)+n(e["source"] is not None)+t(e["source"] or "")+n(len(e["tables"]))
    for T in e["tables"]:
        f=T["family"];k,d={"n1":(0,0),"n2":(1,0),"n3":(2,0)}.get(f) or (3,int(f[1:]))
        o+=n(k)+n(d)+n(T["values"]=="percentages")+n(T["complete"])+n(T["total"] is not None)+n(int(T["total"] or 0))+n(len(T["patterns"]))
        for p,v in T["patterns"]:
            for g in p:o+=t(g)
            x=int(v) if T["values"]=="counts" else int(Decimal(v).scaleb(18))
            o+=x.to_bytes(16,"big")
    return hashlib.sha256(o).hexdigest()
if __name__=="__main__":
    for f in sys.argv[1:]:
        d=json.load(open(f));e=d["external"];print(f,dig(e,d["unicode"])==e["sha256"])
