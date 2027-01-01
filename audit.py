"""Compare recipe ids and payloads against the exact, user-supplied NeoForge artifact."""
import json, sys, zipfile
from pathlib import Path
from collections import Counter
import hashlib
from build import root,pkg,dist,jar_hash
jar=Path(sys.argv[1])
if hashlib.sha512(jar.read_bytes()).hexdigest()!=jar_hash: raise SystemExit("Incorrect Create jar")
base='data/create/recipe/'
with zipfile.ZipFile(jar) as z:
    official={i[len(base):-5]:json.loads(z.read(i)) for i in z.namelist() if i.startswith(base) and i.endswith('.json')}
files=pkg/base
port={p.relative_to(files).as_posix()[:-5]:json.loads(p.read_bytes()) for p in files.rglob('*.json')}
if not official or not port: raise SystemExit("Stage the mod before auditing")
def normal(recipe):
    if not recipe: return None
    d=json.loads(json.dumps(recipe))
    def ingredient(obj):
        if isinstance(obj,dict):
            if obj.keys()=={'item'}:return obj['item']
            if obj.keys()=={'tag'}:return '#'+obj['tag']
        if isinstance(obj,list):return [ingredient(i) for i in obj]
        return obj
    if isinstance(d.get('key'),dict): d['key']={k:ingredient(v) for k,v in d['key'].items()}
    if isinstance(d.get('ingredients'),list): d['ingredients']=[ingredient(i) for i in d['ingredients']]
    for name in ['ingredient','base','addition','template']:
        if name in d:d[name]=ingredient(d[name])
    if isinstance(d.get('result'),dict) and d['result'].get('count')==1:d['result'].pop('count')
    return json.dumps(d,sort_keys=True)
equiv={}
for k in port.keys()-official.keys():equiv.setdefault(normal(port[k]),[]).append(k)
rows=[]
for k in sorted(official.keys()|port.keys()):
    a,b=official.get(k),port.get(k)
    status='port-only' if a is None else 'absent' if b is None else 'equal' if a==b else 'changed'
    same=equiv.get(normal(a),[]) if b is None else []
    if a and b and a!=b and normal(a)==normal(b):status='schema'
    if len(same)==1:status='moved'
    rows.append((k,status,same[0] if len(same)==1 else '',(a or b).get('type',''),json.dumps((a or {}).get('neoforge:conditions',[]),ensure_ascii=False,separators=(',',':'))))
counts=Counter(r[1] for r in rows)
print('JAR',len(official),'port',len(port),dict(counts))
print('missing with NeoForge conditions', sum(r[1]=='absent' and r[4]!='[]' for r in rows))
print('missing unconditional',Counter(r[3] for r in rows if r[1]=='absent' and r[4]=='[]').most_common(10))
dist.mkdir(exist_ok=True)
(dist/'recipes.tsv').write_text('recipe\tstatus\tmatching_id\ttype\tconditions\n'+''.join('\t'.join(r)+'\n' for r in rows),encoding='utf-8')
for name in ['block','item','fluid']:
    print(name,len(list((pkg/'data/create/horizon'/name).rglob('*.json'))))
