"""Generate original Horizon registry entries, sculptures, loot, crafting and translations."""
from pathlib import Path
import json
root = Path(__file__).resolve().parents[1]
ns = "twilight_horizon"
prefix = ns+":"
A, D = "assets/"+ns+"/", "data/"+ns+"/"
ru, en, tab = {}, {}, []
def put(path,obj):
    file=root/(path+".json")
    file.parent.mkdir(parents=True,exist_ok=True)
    file.write_text(json.dumps(obj,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
def lang(key,title,english):
    ru[key]=title
    en[key]=english
def cube(a,b,texture):
    assert all(x<y for x,y in zip(a,b))
    return {"from":a,"to":b,"faces":{f:{"texture":"#"+texture} for f in ["down","up","north","south","west","east"]}}
def shape(name,tex,parts):
    put(A+"models/"+name,{"parent":"minecraft:block/block","textures":{k:"minecraft:block/"+v for k,v in tex.items()},"elements":parts})
def add(name,title,model):
    tab.append(prefix+name)
    lang("item."+ns+"."+name,title,name.replace("_"," ").title())
    put(A+"items/"+name,{"model":{"type":"minecraft:model","model":model}})
def item(name,title,base="paper",picture=None,**meta):
    put(D+"horizon/item/"+name,{"template":"minecraft:"+base,**meta})
    add(name,title,picture or "minecraft:item/"+base)
def trophy(i,k,title,tex):
    name=k+"_trophy"
    put(D+"horizon/block/"+name,{"template":"minecraft:stone","properties":{"hardness":1.0,"requires_tool":False,"occludes":False,"sounds":"minecraft:stone"}})
    lang("block."+ns+"."+name,"Трофей «"+title+"»",k.title()+" Trophy")
    add(name,ru["block."+ns+"."+name],prefix+"block/"+name)
    put(A+"blockstates/"+name,{"variants":{"":{"model":prefix+"block/"+name}}})
    parts=[cube([1,0,1],[15,2,15],"rim"),cube([2,2,2],[14,3,14],"gold"),cube([3,3,3],[13,11,13],"stone"),cube([5,6,2],[11,8,3],"rim"),cube([7,6,1],[9,9,3],"gold")]
    for x in [2,11]:
        parts.append(cube([x,9,5],[x+3,12+i%4,10],"gold"))
    for j in range(i%3+1):
        parts.append(cube([5+2*j,11,7],[6+2*j,14,9],"rim"))
    shape("block/"+name,{"stone":tex,"particle":tex,"gold":"gold_block","rim":"polished_blackstone"},parts)
    put(D+"loot_table/blocks/"+name,{"type":"minecraft:block","pools":[{"rolls":1,"entries":[{"type":"minecraft:item","name":prefix+name}]}]})
def recipe(name,pattern,keys,result=None,count=1):
    assert all(len(s)==len(pattern[0]) for s in pattern) and set(''.join(pattern).strip().replace(' ',''))==set(keys)
    put(D+"recipe/"+name,{"type":"minecraft:crafting_shaped","category":"misc","pattern":pattern,"key":keys,"result":{"id":prefix+(result or name),"count":count}})
def entity(k,title,hp,speed,base="villager"):
    put(D+"horizon/entity_type/"+k,{"template":"minecraft:"+base,"attributes":{"minecraft:max_health":float(hp),"minecraft:movement_speed":speed},"sounds":dict.fromkeys(["ambient","hurt","death"],"none")})
    lang("entity."+ns+"."+k,title,k.replace("_"," ").title())
bosses=[
 ("briar","Шипохвост",120,"prismarine","Чешуя чащи"),
 ("mirror","Зеркальник",100,"amethyst_block","Осколок зеркала"),
 ("morel","Боровик",100,"red_mushroom_block","Грибная сердцевина"),
 ("cinder","Трёхголовый угольник",240,"magma_block","Огненная капля"),
 ("vigil","Караул",54,"cut_copper","Призрачный металл"),
 ("storm","Грозовой колокол",180,"blackstone","Грозовой кристалл"),
 ("rime","Седой великан",180,"snow_block","Снежный мех"),
 ("aurora","Хранительница сияния",160,"blue_ice","Полярная слеза"),
 ("roots","Корневик",120,"moss_block","Живая сердцевина"),
 ("cloud","Облачный каменщик",200,"quartz_block","Облачная руда"),
 ("dawn","Страж рассвета",280,"purpur_block","Луч рассвета")]
for i,(k,title,hp,tex,material) in enumerate(bosses):
    entity(k,title,hp,0.27 if i!=0 else 0.34)
    trophy(i,k,title,tex)
    recipe(k+"_trophy",["MMM","MSM","MMM"],{"M":prefix+k+"_shard","S":"minecraft:stone_bricks"})
    item(k+"_shard",material,picture=prefix+"item/"+k+"_shard")
    shape("item/"+k+"_shard",{"particle":tex,"stone":tex,"rim":"gold_block"},[cube([5,3,5],[11,13,11],"stone"),cube([6,1,6],[10,15,10],"stone"),cube([4,6,4],[12,8,12],"rim")])
item("atlas","Карта сумерек","paper","minecraft:item/map",max_stack_size=1)
item("stew","Грибное рагу","mushroom_stew")
item("beans","Волшебные бобы",picture="minecraft:item/cocoa_beans")
item("lamp","Лампа углей",picture="minecraft:item/lantern",max_stack_size=1)
item("trap","Ловушка грозы",picture="minecraft:item/compass",max_stack_size=1)
recipe("atlas",[" P ","FCF"," P "],{"F":"minecraft:glowstone_dust","C":"minecraft:compass","P":"minecraft:paper"})
recipe("stew",["M","B"],{"M":prefix+"morel_shard","B":"minecraft:bowl"})
recipe("beans",["M","B"],{"M":prefix+"roots_shard","B":"minecraft:wheat_seeds"})
recipe("lamp",["S","L"],{"S":prefix+"cloud_shard","L":"minecraft:lantern"})
recipe("trap",["S","R"],{"S":prefix+"vigil_shard","R":"minecraft:redstone"})

def relic(k,title,tex):
    item(k,title,picture=prefix+"item/"+k,max_stack_size=1)
    shape("item/"+k,{"particle":tex,"focus":tex,"metal":"gold_block","wood":"dark_oak_planks"},
        [cube([7,0,7],[9,11,9],"wood"),cube([5,9,6],[11,11,10],"metal"),
         cube([6,11,6],[10,16,10],"focus"),cube([4,10,7],[6,14,9],"metal"),cube([10,10,7],[12,14,9],"metal")])
for name,label,tex,mat in [
    ("ward","Скипетр защиты","diamond_block","vigil"),
    ("drain","Скипетр жизни","redstone_block","morel"),
    ("blink","Скипетр перехода","amethyst_block","briar"),
    ("winter","Скипетр метели","blue_ice","aurora"),
    ("sun","Скипетр рассвета","gold_block","dawn")]:
    relic(name,label,tex)
    recipe(name,[" M "," S "," B "],{"M":prefix+mat+"_shard","S":prefix+"mirror_shard","B":"minecraft:stick"})
patterns={
 "helmet":("Шлем",["MMM","M M"]),"chestplate":("Кираса",["M M","MMM","MMM"]),
 "leggings":("Поножи",["MMM","M M","M M"]),"boots":("Сапоги",["M M","M M"]),
 "pickaxe":("Кирка",["MMM"," S "," S "]),"shovel":("Лопата",["M","S","S"]),
 "hoe":("Мотыга",["MM"," S"," S"]),"axe":("Топор",["MM","MS"," S"])}
recovery=[]
for k,label,tier,ingredient in [
    ("ironwood","из железного дерева","iron","roots"),
    ("leaf","из стальных листьев","iron","briar"),
    ("fire","пламени","diamond","cinder"),
    ("knight","ночной стражи","diamond","vigil"),
    ("snow","снежного зверя","iron","rime"),
    ("polar","сияния","diamond","aurora")]:
    for kind,(ru_kind,pattern) in patterns.items():
        name=k+"_"+kind
        item(name,ru_kind+" "+label,tier+"_"+kind)
        keys={"M":prefix+ingredient+"_shard"}
        if "S" in "".join(pattern): keys["S"]="minecraft:stick"
        recipe(name,pattern,keys)
        recovery.append((prefix+name,prefix+ingredient+"_shard","".join(pattern).count("M")))
for name,title,k,pattern in [
    ("life_charm","Амулет жизни","morel",[" M ","MGM"," M "]),
    ("life_charm_2","Сильный амулет жизни","life_charm",["MM","MM"])]:
    item(name,title,picture=prefix+"item/"+name)
    shape("item/"+name,{"particle":"gold_block","core":"emerald_block" if name.endswith("_2") else "redstone_block","rim":"gold_block"},
          [cube([3,5,6],[13,11,10],"rim"),cube([5,3,6],[11,13,10],"rim"),cube([5,5,5],[11,11,11],"core")])
    recipe(name,pattern,{"M":prefix+"morel_shard","G":"minecraft:golden_apple"} if k=="morel" else {"M":prefix+"life_charm"})
for k,title,_,tex,_ in bosses:
    name=k+"_brick"
    put(D+"horizon/block/"+name,{"template":"minecraft:stone","properties":{"hardness":1.5,"requires_tool":False}})
    lang("block."+ns+"."+name,"Резной камень «"+title+"»",k.title()+" Inlay")
    add(name,ru["block."+ns+"."+name],prefix+"block/"+name)
    put(A+"blockstates/"+name,{"variants":{"":{"model":prefix+"block/"+name}}})
    shape("block/"+name,{"particle":tex,"stone":tex,"rim":"polished_blackstone"},
          [cube([0,0,0],[16,2,16],"rim"),cube([0,2,0],[16,14,16],"stone"),cube([0,14,0],[16,16,16],"rim")])
    put(D+"loot_table/blocks/"+name,{"type":"minecraft:block","pools":[{"rolls":1,"entries":[{"type":"minecraft:item","name":prefix+name}]}]})
    recipe(name,["SSS","SMS","SSS"],{"S":"minecraft:stone_bricks","M":prefix+k+"_shard"},count=8)
# The order here is also the biome table order in wildlife.rs.
fauna=[
 ("stag","Лесной олень",18,0.29,"wolf","spruce_planks","twilight_horizon:venison"),
 ("boar","Кабан",16,0.24,"wolf","brown_terracotta","minecraft:porkchop"),
 ("squirrel","Белка",6,0.35,"cat","acacia_planks","minecraft:sweet_berries"),
 ("bunny","Сумеречный кролик",5,0.3,"cat","birch_planks","minecraft:rabbit"),
 ("raven","Ворон",8,0.28,"parrot","black_concrete","twilight_horizon:quill"),
 ("finch","Лесная пичуга",5,0.3,"parrot","light_blue_terracotta","minecraft:feather"),
 ("penguin","Пингвин",10,0.19,"cat","blackstone","minecraft:cod"),
 ("glowbug","Светлячок",4,0.26,"parrot","yellow_concrete","twilight_horizon:glow"),
 ("beetle","Рогатый жук",18,0.23,"zombie","green_terracotta","twilight_horizon:chitin"),
 ("miner","Пещерный рудокоп",16,0.3,"zombie","blue_terracotta","minecraft:raw_iron"),
 ("snow_hound","Полярная гончая",24,0.32,"zombie","snow_block","minecraft:snowball"),
 ("mist","Туманный дух",22,0.25,"zombie","cyan_terracotta","minecraft:glowstone_dust"),
 ("troll","Горный тролль",40,0.2,"zombie","moss_block","minecraft:emerald"),
 ("spider","Паук чащи",14,0.32,"zombie","brown_concrete","minecraft:string")]
for k,title,hp,speed,base,tex,drop in fauna:
    entity(k,title,hp,speed,base)
for name,title,base in [("venison","Оленина","beef"),("roast","Жареная оленина","cooked_beef"),
                        ("quill","Воронье перо","feather"),("glow","Пыльца светлячка","glowstone_dust"),
                        ("chitin","Хитин","flint")]:
    item(name,title,base)
for how,time in [("smelting",200),("smoking",100),("campfire_cooking",600)]:
    put(D+"recipe/roast_"+how,{"type":"minecraft:"+how,"category":"food","ingredient":prefix+"venison",
         "result":{"id":prefix+"roast"},"experience":0.35,"cookingtime":time})
recipe("field_map",[" P ","GQG"," P "],{"P":"minecraft:paper","G":prefix+"glow","Q":prefix+"quill"},"atlas")
recipe("shell_brick",["CC","CC"],{"C":prefix+"chitin"},"briar_brick",4)
def timber(name,title,wood,detail,core=False):
    put(D+"horizon/block/"+name,{"template":"minecraft:oak_planks","properties":{"hardness":2.0,"requires_tool":False}})
    lang("block."+ns+"."+name,title,name.replace("_"," ").title())
    add(name,title,prefix+"block/"+name)
    put(A+"blockstates/"+name,{"variants":{"":{"model":prefix+"block/"+name}}})
    if core:
        parts=[cube([0,2,0],[16,14,16],"wood"),cube([0,0,0],[16,2,16],"band"),cube([0,14,0],[16,16,16],"band")]
        for face in range(4):
            for radius,depth,tex in [(4,0.05,"band"),(3,0.1,"gem"),(1,0.15,"light")]:
                a,b=8-radius,8+radius
                lo,hi=(16-depth,16+depth) if face<2 else (-depth,depth)
                parts.append(cube([a,a,lo],[b,b,hi],tex) if face%2 else cube([lo,a,a],[hi,b,b],tex))
        shape("block/"+name,{"particle":wood,"wood":wood,"gem":detail,"band":"polished_blackstone","light":"sea_lantern"},parts)
    else:
        put(A+"models/block/"+name,{"parent":"minecraft:block/cube_bottom_top","textures":{"side":"minecraft:block/"+wood,"top":"minecraft:block/"+detail,"bottom":"minecraft:block/"+detail}})
    put(D+"loot_table/blocks/"+name,{"type":"minecraft:block","pools":[{"rolls":1,"entries":[{"type":"minecraft:item","name":prefix+name}]}]})
for name,title,wood,gem,mat in [
    ("time","времени","birch","gold_block","mirror"),
    ("mine","недр","spruce","diamond_block","roots"),
    ("change","превращений","cherry","amethyst_block","briar"),
    ("order","порядка","dark_oak","emerald_block","vigil")]:
    timber(name+"_log","Ствол дерева "+title,wood+"_log",wood+"_log_top")
    timber(name+"_planks","Доски дерева "+title,wood+"_planks",wood+"_planks")
    timber(name+"_heart","Сердце дерева "+title,wood+"_log",gem,True)
    recipe(name+"_planks",["W"],{"W":prefix+name+"_log"},count=4)
    recipe(name+"_heart",["WWW","WMW","WWW"],{"W":prefix+name+"_planks","M":prefix+mat+"_shard"})
    for end,pattern,num in [("stick",["P","P"],4),("crafting_table",["PP","PP"],1),("chest",["PPP","P P","PPP"],1)]:
        put(D+"recipe/"+name+"_"+end,{"type":"minecraft:crafting_shaped","category":"misc","pattern":pattern,"key":{"P":prefix+name+"_planks"},"result":{"id":"minecraft:"+end,"count":num}})
timber("unweaver","Стол разборки","stripped_dark_oak_log","crafting_table_top",True)
recipe("unweaver",["PPP","MCM","PPP"],{"P":"minecraft:oak_planks","M":prefix+"morel_shard","C":"minecraft:crafting_table"})
lang("itemGroup.twilight_horizon.expedition","Сумеречный лес","Twilight Horizon")
put(D+"horizon/creative_tab/expedition",{"title":"itemGroup.twilight_horizon.expedition","icon":prefix+"atlas","items":tab})
put(A+"lang/ru_ru",ru)
put(A+"lang/en_us",en)
catalog="//! Generated with scripts/content.py. Order matches atlas::NAMES.\n"
for key,data in [("IDS",[prefix+k for k,*_ in bosses]),("TITLES",[s[1] for s in bosses]),("SPRITES",["minecraft:block/"+s[3] for s in bosses])]:
    catalog+="pub const "+key+": [&str; 11] = "+json.dumps(data,ensure_ascii=False)+";\n"
for key,data in [("FAUNA",[prefix+s[0] for s in fauna]),("SKINS",["minecraft:block/"+s[5] for s in fauna]),("LOOT",[s[6] for s in fauna])]:
    catalog+=f"pub const {key}: [&str; {len(data)}] = "+json.dumps(data,ensure_ascii=False)+";\n"
catalog+="pub const RECOVERY: [(&str, &str, u32); "+str(len(recovery))+"] = [\n"
for name,mat,num in recovery:
    catalog+=f'("{name}", "{mat}", {num}),\n'
catalog+="];\n"
(root/"src/catalog.rs").write_text(catalog,encoding="utf-8")
