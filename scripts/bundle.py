"""Verify the assembled .hmod against the source tree, then package the Windows install."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import json
import hashlib
import tomllib

root = Path(__file__).resolve().parents[1]
manifest = tomllib.loads((root / "horizon-mod.toml").read_text())
package = tomllib.loads((root / "Cargo.toml").read_text())
assert package["package"]["version"] == manifest["version"]
out = root / "target/horizon-mod"
key = manifest["id"]
mod = out / (key + ".hmod")
dest = out / f'{manifest["name"].replace(" ", "-")}-{manifest["version"]}-Windows.zip'
with ZipFile(mod) as z:
    assert z.testzip() is None
    uses = json.loads(z.read("uses.json"))
    assert uses["schema"] == 1 and uses["made_for"] == manifest["native"]["horizon"]
    assert uses["entries"] and all(e["hash"] for e in uses["entries"])
    assert len({e["id"] for e in uses["entries"]}) == len(uses["entries"])
    files = {"Cargo.toml", "horizon-mod.toml", "uses.json"}
    files.update({"README.md", "README.en.md"})
    for folder in ["src", "data", "assets"]:
        files.update(p.relative_to(root).as_posix() for p in (root / folder).rglob("*") if p.is_file())
    if "Cargo.lock" in z.namelist():
        files.add("Cargo.lock")
    assert len(z.namelist()) == len(files) and files == set(z.namelist()), files ^ set(z.namelist())
    for name in files:
        if name != "uses.json":
            assert z.read(name) == (root / name).read_bytes(), name
        if name.endswith(".json"):
            json.loads(z.read(name))
    assert key == "twilight_horizon" and "src/forest.rs" in files
    a=f"assets/{key}/"
    d=f"data/{key}/"
    def read(name):
        return json.loads(z.read(name+".json"))
    def group(folder):
        return {key+":"+p[len(folder):-5] for p in files if p.startswith(folder) and p.endswith(".json")}
    blocks=group(d+"horizon/block/")
    items=group(d+"horizon/item/")
    mobs=group(d+"horizon/entity_type/")
    inventory=items | blocks
    assert not (blocks & items)
    assert inventory==group(a+"items/")
    tab=read(d+"horizon/creative_tab/expedition")["items"]
    assert set(tab)==inventory and len(tab)==len(inventory)
    for locale in ["ru_ru","en_us"]:
        text=read(a+"lang/"+locale)
        for group_name,entries in [("entity",mobs),("block",blocks),("item",inventory)]:
            for id in entries:
                assert text[group_name+"."+id.replace(":",".")],id
    for id in blocks:
        name=id.split(":")[1]
        assert read(d+"loot_table/blocks/"+name)["pools"][0]["entries"][0]["name"]==id
        assert read(a+"blockstates/"+name)["variants"][""]["model"]==key+":block/"+name
    for id in inventory:
        model=read(a+"items/"+id.split(":")[1])["model"]["model"]
        if model.startswith(key+":"):
            obj=read(a+"models/"+model.split(":")[1])
            for box in obj.get("elements",[]):
                for face in box["faces"].values():
                    assert face["texture"][1:] in obj["textures"]
    seen={}
    recipes=group(d+"recipe/")
    for id in recipes:
        obj=read(d+"recipe/"+id.split(":")[1])
        result=obj["result"]["id"]
        for reference in [result,*obj.get("key",{}).values(),obj.get("ingredient","minecraft:air")]:
            assert reference.startswith("minecraft:") or reference in inventory,reference
        if "pattern" in obj:
            pat=tuple(tuple(obj["key"].get(c,"") for c in row) for row in obj["pattern"])
            assert 0<len(pat)<=3 and all(0<len(row)<=3 for row in pat)
            sig=min(pat,tuple(row[::-1] for row in pat))
            assert sig not in seen,(id,seen.get(sig))
            seen[sig]=id
    for id in mobs:
        if id+"_shard" in inventory:
            assert id+"_trophy" in blocks and id+"_trophy" in recipes
    print(len(mobs),"entities,",len(items),"items,",len(blocks),"blocks,",len(recipes),"recipes")
with ZipFile(dest,"w",compression=ZIP_DEFLATED) as z:
    z.write(mod,mod.name)
    z.write(root / "README.md","README-RU.md")
    z.write(root / "PARITY.md","PARITY-RU.md")
    if (root/"scripts/content.py").exists():
        z.write(root/"scripts/content.py","scripts/content.py")
    z.write(root/"scripts/bundle.py","scripts/bundle.py")
with ZipFile(dest) as z:
    assert z.testzip() is None and z.read(mod.name) == mod.read_bytes()
print(hashlib.sha256(dest.read_bytes()).hexdigest(),dest)
