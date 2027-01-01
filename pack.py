from build import root,dist,sdks,jar_hash
import hashlib, json, os, shutil, tempfile, subprocess, zipfile, re
from pathlib import Path
os.chdir(root)
def sha(file):return hashlib.sha256(file.read_bytes()).hexdigest()
pins={rev[:7]:[rev,mc,sha(dist/(rev[:7]+'.hmod'))] for mc,versions in sdks.items() for rev in versions}
def check(profile,jar,ok=True):
    child=subprocess.run([exe,'--fixture',profile,jar],capture_output=True)
    if child.returncode != (0 if ok else 1): raise RuntimeError((child.returncode,child.stderr))
exe=dist/'Zenith-Create-Setup.exe'
with tempfile.TemporaryDirectory(dir=root/'target') as tmp:
    temp=Path(tmp)
    manifest=temp/'Manifest.cs'
    manifest.write_text('using System.Collections.Generic; static class Manifest { public const string Jar="'+jar_hash+'"; public static readonly Dictionary<string,string[]> Sdk = new Dictionary<string,string[]>{'+
                        ','.join('{"'+pin+'",new string[]{'+','.join('"'+x+'"' for x in info)+'}}' for pin,info in pins.items())+'};}',encoding='utf8')
    csc=Path(os.environ['WINDIR'])/'Microsoft.NET/Framework64/v4.0.30319/csc.exe'
    subprocess.run([csc,'/nologo','/target:winexe','/optimize+','/codepage:65001','/r:System.Web.Extensions.dll','/r:System.Windows.Forms.dll','/r:System.Drawing.dll','/out:'+str(exe),'Setup.cs',manifest],check=True)
    (temp/'.test-profile').touch()
    import sys
    jar=Path(sys.argv[1])
    cfg=temp/'current.json'
    game=temp/'game'
    game.mkdir()
    flags=game/'horizon-mods.txt'
    old='mod.unrelated:true\nmod.zenith_create:true\n'
    flags.write_text(old)
    cfg.write_text('{"minecraft":"26.3","version":"280c0ed"}')
    check(temp,jar,False)
    assert flags.read_text()==old
    for i,(pin,(rev,mc,digest)) in enumerate(pins.items()):
        cfg.write_text(json.dumps({'version':'Nightly 2026-12-31 · '+pin,'minecraft':mc},ensure_ascii=False),encoding='utf8')
        if not i:
            check(temp,cfg,False)
            assert flags.read_text()==old
        check(temp,jar)
        check(temp,jar)
        assert flags.read_text()==old+'mod.create_rs:true\n'
        out=game/'horizon-mods/create_rs.hmod'
        assert sha(out)==digest
    out.write_bytes(b'unknown build')
    check(temp,jar,False)
    assert out.read_bytes()==b'unknown build'
    assert any(p.read_text()==old for p in (temp/'zenith-create-backup').glob('*/horizon-mods.txt'))
    print('Installer: repeated install, SDK changes, backups, wrong JAR, unknown SDK and foreign mod checks passed')
(dist/'manifest.json').write_text(json.dumps({'sha512':jar_hash,'builds':pins},indent=2))
if '--test' in sys.argv:sys.exit(0)
archives=['Zenith-Create-0.2.0-beta.1.zip','Zenith-Create-0.2.0-source.zip']
with zipfile.ZipFile(dist/archives[0],'w',compression=zipfile.ZIP_DEFLATED) as z:
    for name in ['PORT.md','mod/LICENSE','mod/NOTICE.md','reference/LICENSE.md','dist/recipes.tsv','dist/manifest.json','dist/'+exe.name]+['dist/'+k+'.hmod' for k in pins]:
        z.write(name,Path(name).name)
with zipfile.ZipFile(dist/archives[1],'w',compression=zipfile.ZIP_DEFLATED) as z:
    for name in ['LICENSE','PORT.md','README.md','MODULES.md','Setup.cs','build.py','sdk.json','audit.py','parity.py','pack.py','reference/LICENSE.md','reference/gradle.properties','oracle/scenarios.tsv','oracle/results/scenarios.tsv','oracle/results/stress.tsv','dist/recipes.tsv']:
        z.write(name)
    for folder in ['mod','tools','reference/src/main/java']:
        for path in sorted(Path(folder).rglob('*')):
            if not path.is_file() or any(p in ['target','.horizon','__pycache__'] for p in path.parts):continue
            if path.suffix not in ['.py','.java','.rs','.txt','.json','.md','.toml','.lock'] and path.name!='LICENSE':continue
            z.write(path)
for file in archives:
    with zipfile.ZipFile(dist/file) as z:assert z.testzip()==None
    print(file,sha(dist/file))
(dist/'SHA256SUMS.txt').write_text(''.join(sha(dist/file)+'  '+file+'\n' for file in archives),encoding='ascii')
