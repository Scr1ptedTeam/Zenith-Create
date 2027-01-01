"""Zenith Create: package the port, selecting the matching Horizon WASM API."""
from pathlib import Path
import os, hashlib, json, shutil, subprocess, sys
root = Path(__file__).resolve().parent
src, pkg, dist = root/'mod', root/'target'/'package', root/'dist'
sdks = json.loads((root/'sdk.json').read_text(encoding="utf-8-sig"))
jar_hash = (src/'horizon-mod.toml').read_text().split('sha512 = "')[1].split('"')[0]
def replace(name, *pairs):
    path = pkg/'src'/name
    data = path.read_text(encoding='utf8')
    for before, after in pairs:
        if data.count(before) != 1:
            raise RuntimeError(f"Check SDK adapter: {name}, {before}")
        data = data.replace(before, after)
    path.write_text(data, encoding='utf8')

def old_sdk():
    replace("parts.rs", ("fn neighbor_changed(&self, level: &mut dyn LevelTicksHost", "fn neighbor_changed(&self, level: &mut dyn LevelWriteHost"),
            ("fn use_animation(&self, host: &dyn ClientHost", "fn use_animation(&self, host: &dyn mod_api::Host"))
    replace("compat/items.rs", ("fn use_animation(host: &dyn ClientHost", "fn use_animation(host: &dyn mod_api::Host"),
            ("create().use_animation(&Adapter::Client(host)", "create().use_animation(&Adapter::Base(host)"))
    # c666da0 doesn't expose look or sneak here. No fabricated cursor inputs.
    replace("compat/events.rs", ("yaw: c.yaw,", "yaw: 0.0,"), ("pitch: c.pitch,", "pitch: 0.0,"), ("sneaking: c.sneaking,", "sneaking: false,"),
            ("fn neighbor_changed(level: &mut dyn mod_api::LevelTicksHost", "fn neighbor_changed(level: &mut dyn mod_api::LevelWriteHost"))
    replace("machines/cog_placement.rs", ("context.sneaking,", "false,"))
    replace("compat/containers.rs",
            ("menu: old.menu,", "menu: old.menu, facing: None,"),
            ("kind, move |_, at| {\n            Some(Box::new(CreateItems { block, container: handler.clone(), at }))",
             "kind, move |_, _, _, offer| {\n            let container = handler.clone();\n            offer.offer(move |_, at| Box::new(CreateItems { block, container, at }));"),
            ("move |_, at, _, _| Some(Box::new(CustomFluids { at }))",
             "move |_, _, _, _, _, offer| offer.offer(|_, at| Box::new(CustomFluids { at }))"))

def prepare(rev):
    shutil.copytree(src/'src',pkg/'src',dirs_exist_ok=True,ignore=shutil.ignore_patterns('target','__pycache__','.horizon','Cargo.lock'))
    (pkg/'Cargo.toml').write_text((src/'Cargo.toml').read_text(encoding='utf8')+f"\n[package.metadata.horizon]\nsdk = '{rev}'\n", encoding='utf8')
    (pkg/'horizon-mod.toml').write_text((src/'horizon-mod.toml').read_text(encoding='utf8').split('# Native code')[0],encoding='utf8')
    if rev.startswith('c666da0'): old_sdk()
    if not rev.startswith('b7fad5b'):
        # Earlier SDKs lack PlayerRef.locale. Infer the hint language from the translated item.
        replace('machines/value_box_draw.rs', ('let locale = host.new_client().and_then(|h| h.local_player()?.locale(h));',
            'let locale = say(host, "item.create.wrench").to_lowercase().contains("ключ").then_some("ru");'))

def build(rev):
    prepare(rev)
    subprocess.run(['cargo','horizon-mod','build','--wasm'],cwd=pkg,check=True)
    artifact = pkg/'target/horizon-mod/create_rs.hmod'
    subprocess.run(['cargo','horizon-mod','check',str(artifact)],cwd=pkg,check=True)
    dist.mkdir(exist_ok=True)
    shutil.copyfile(artifact,dist/(rev[:7]+'.hmod'))

if __name__ == '__main__':
    os.chdir(root)
    if len(sys.argv)<3: raise SystemExit('build.py <Create.jar | --reuse> <sdk7> [...]')
    if sys.argv[1]!='--reuse':
        jar = Path(sys.argv[1]).resolve()
        if hashlib.sha512(jar.read_bytes()).hexdigest()!=jar_hash: raise SystemExit('Expected Create NeoForge 6.0.10')
        subprocess.run([sys.executable,'-B','tools/stage_package.py',str(jar)],check=True)
    elif not (pkg/'data/create').is_dir(): raise SystemExit('Stage a jar first')
    for short in sys.argv[2:]:
        rev, = [r for lst in sdks.values() for r in lst if r[:7]==short]
        build(rev)
