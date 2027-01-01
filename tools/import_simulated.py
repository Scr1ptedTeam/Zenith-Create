"""Convert an extracted Simulated 1.3.3 bundle (META-INF/jarjar) to Horizon data.
Usage: python tools/import_simulated.py <directory containing the three extracted modules>
Run from the mod root. Existing native overrides take precedence.
"""
from pathlib import Path
import sys,json,collections,itertools,re

def load(path):
    return json.loads(Path(path).read_text(encoding='utf-8'))
def emit(path,value):
    path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text(json.dumps(value,ensure_ascii=False,indent=2)+'\n',encoding='utf-8',newline='\n')

def options(state):
    fields=collections.defaultdict(set)
    def field(k,v):
        if isinstance(v,list):
            for sub in v:
                for a,b in sub.items():field(a,b)
        else:fields[k].update(str(v).lower().split('|'))
    for key in state.get('variants',{}):
        for pair in key.split(','):
            if '=' in pair:field(*pair.split('=',1))
    for part in state.get('multipart',[]):
        for k,v in part.get('when',{}).items():field(k,v)
    return fields

def block(name,state):
    if name in ['propeller_bearing','gyroscopic_propeller_bearing']:
        return load('data/create/horizon/block/mechanical_bearing.json')
    fields=options(state)
    props={'hardness':1.5,'explosion_resistance':6.0,'occludes':False,'requires_tool':False}
    result={'template':'minecraft:stone','properties':props}
    if name.endswith(('_envelope','_symmetric_sail')):
        props.update(hardness=.8,explosion_resistance=.8,sounds='minecraft:white_wool')
    if name.endswith('_symmetric_sail'):
        result['shapes']={'properties':['axis'],'values':{k:[[*(.375 if i==axis else 0 for i in range(3)),*(.625 if i==axis else 1 for i in range(3))]] for axis,k in enumerate('xyz')}}
    if name=='adjustable_burner':
        result['shapes']={'properties':['powered'],'values':{k:[[0,0,0,1,.5625,1]] for k in ['true','false']}}
    for key,values in sorted(fields.items()):
        if values <= {'true','false'}:values={'true','false'}
        default=next((v for v in ['false','0','up','y','north','fire','small','center','floor'] if v in values),min(values))
        spec={'type':'boolean'} if values=={'true','false'} else {'type':'enum','values':sorted(values)}
        result.setdefault('state_properties',{})[key]=spec
        result.setdefault('default_state',{})[key]=default
    return result

def ingredient(v):
    if isinstance(v,list):return [ingredient(x) for x in v]
    if isinstance(v,dict):return v['item'] if 'item' in v else '#'+v['tag']
    return v

def run(bundle):
    tab=Path('data/physblock/horizon/creative_tab/kinetics.json')
    old=load(tab)
    old['title']='Create'
    emit(tab,old)
    for ns,icon,title in [('aeronautics','propeller_bearing','Aeronautics'),('simulated','white_symmetric_sail','Create Simulated'),('offroad','wheel_mount','Offroad')]:
        source=next(bundle.glob('dev.*.'+ns+'-neoforge-1.21.1-1.3.3'))
        art=source/'assets'/ns
        source=source/'data'/ns
        dest=Path('data')/ns
        ids=[]
        for p in sorted((art/'blockstates').glob('*.json')):
            name=p.stem
            if name=='levitite_blend': continue # Liquid, not a placeable block item.
            key=ns+':'+name
            output=dest/'horizon/block'/p.name
            has_item=(art/'models/item'/p.name).exists()
            if key not in old['items']:
                b=block(name,load(p))
                if not has_item:b['item']=False
                emit(output,b)
                if has_item:
                    loot=load('data/aeronautics/loot_table/blocks/wooden_propeller.json')
                    loot['pools'][0]['entries'][0]['name']=key
                    emit(dest/'loot_table/blocks'/p.name,loot)
        for p in sorted((art/'models/item').glob('*.json')):
            key=ns+':'+p.stem
            if key in old['items']:continue
            if not (art/'blockstates'/p.name).exists():
                emit(dest/'horizon/item'/p.name,{'template':'minecraft:paper'})
            emit(Path('assets')/ns/'items'/p.name,{'model':{'type':'minecraft:model','model':ns+':item/'+p.stem}})
            ids.append(key)
        emit(tab.with_name(ns+'.json'),{'title':title,'icon':ns+':'+icon,'items':ids})
        recipes=0
        for p in sorted((source/'recipe').rglob('*.json')):
            rec=load(p)
            if rec['type'] not in ('minecraft:crafting_shaped','minecraft:crafting_shapeless'):continue
            if 'key' in rec:rec['key']={k:ingredient(v) for k,v in rec['key'].items()}
            else:rec['ingredients']=ingredient(rec['ingredients'])
            emit(dest/p.relative_to(source),rec)
            recipes+=1
        for p in (source/'tags/item').rglob('*.json'):
            emit(dest/p.relative_to(source),json.loads(p.read_text(encoding='utf-8').replace('#c:slime_balls','#c:slimeballs')))
        print(ns,len(list((dest/'horizon/block').glob('*.json'))),'blocks,',len(ids),'new items,',recipes,'recipes')

if __name__=='__main__':run(Path(sys.argv[1]))
