import sys,random,tempfile
sys.path[:0]=['/home/claude/oraculo','/home/claude/proto/prototipo']
from secuencial_es import oraculo; import evaluar
random.seed(27); P=list("aeiouydeszñÑAEÉÍáéíóúüÜàêÿýÝQ@'\\{}[]^`´¨~+*<>,.-_ 1234567890!\"#$%&/()=?¿¡|°¬ºª·€çÇ«»—ōçb  ")
mal=0
for r in range(40):
    L=[''.join(random.choices(P,k=random.choice([0,1,2,3,40,400]))) for _ in range(60)]
    with tempfile.NamedTemporaryFile('w',suffix='.txt',encoding='utf-8',newline='') as f:
        f.write('\n'.join(L)); f.flush(); c=evaluar.volcar(f.name)
    for p in('RT','LT'):
        x,y=evaluar.evaluar(c,p),oraculo(L,p)
        for k in y:
            a=x[k]; a={i:n for i,n in a.items() if n} if isinstance(a,dict) else (a or 0)
            if a!=y[k]: mal+=1; print(r,p,k)
print('fuzz: 40 textos x 2 pulgares, diferencias',mal)
