// Exercise the real desktop backend against the installed isolated November catalogue.
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {createServer} from 'node:net';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve,join} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {chromium} from '@playwright/test';

const root=resolve(import.meta.dirname,'..');
const evidence=resolve(process.env.UNLIMITED_NINJA_SMOKE_EVIDENCE || join(root,'target/november-2026-validation'));
const profile=resolve(process.argv[2] || join(evidence,'profile-reviewed'));
await mkdir(evidence,{recursive:true});
const listener=createServer();
listener.listen(0,'127.0.0.1');
await once(listener,'listening');
const port=listener.address().port;
await new Promise(r=>listener.close(r));
const executable=resolve(process.env.UNLIMITED_NINJA_SMOKE_EXECUTABLE || join(root,'target/debug/unlimited-ninja-desktop.exe'));
const child=spawn(executable,[],{
  cwd:root,windowsHide:true,stdio:['ignore','pipe','pipe'],
  env:{...process.env,UNLIMITED_NINJA_TEST_DATA_DIR:profile,
    WEBVIEW2_USER_DATA_FOLDER:join(evidence,'webview'),
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${port} --remote-debugging-address=127.0.0.1`}
});
let log=''; child.stdout.on('data',x=>log+=x);child.stderr.on('data',x=>log+=x);
let browser;
const checks=[];
try {
  const endpoint=`http://127.0.0.1:${port}`;
  let ready=false;
  const deadline=Date.now()+60000;
  while(Date.now()<deadline){
    if(child.exitCode!==null)throw new Error(log);
    try {ready=(await fetch(endpoint+'/json/version',{signal:AbortSignal.timeout(500)})).ok;}catch{}
    if(ready)break;
    await delay(200);
  }
  assert.ok(ready,'WebView2 started');
  browser=await chromium.connectOverCDP(endpoint);
  const page=browser.contexts()[0].pages()[0];
  await page.waitForURL(/tauri\.localhost/,{waitUntil:'domcontentloaded',timeout:60000});
  const invoke=(command,args={})=>page.evaluate(({command,args})=>window.__TAURI_INTERNALS__.invoke(command,args),{command,args});
  const runtime=await invoke('get_runtime_paths');
  await writeFile(join(evidence,'runtime-paths.json'),JSON.stringify(runtime,null,2));
  const ninjas=await invoke('list_ninjas');
  assert.equal(ninjas.length,83);
  const ninjaIds=['ninja:source_1560725954488172585','ninja:source_1570387175424528445'];
  for(const [i,id] of ninjaIds.entries()){
    const summary=ninjas.find(n=>n.id===id);
    assert.equal(summary.release_year,2026);assert.equal(summary.release_month,i?11:10);
    const detail=await invoke('get_ninja',{id});
    assert.deepEqual(detail.assets.map(a=>a.role).sort(),['PORTRAIT','SKILL_PREVIEW','STATS_CARD']);
    for(const a of detail.assets){
      const received=await page.evaluate(async a=>{
        const url=window.__TAURI_INTERNALS__.convertFileSrc(a.asset_id,'catalogue-asset');
        return await new Promise((resolve,reject)=>{
          const picture=new Image();
          const timeout=setTimeout(()=>reject(new Error('Image timeout: '+url)),10000);
          picture.onload=()=>{clearTimeout(timeout);resolve({width:picture.naturalWidth,height:picture.naturalHeight});};
          picture.onerror=()=>{clearTimeout(timeout);reject(new Error('Image unavailable: '+url));};
          picture.src=url;
        });
      },a);
      assert.ok(received.width>0 && received.height>0);
    }
    const options=await invoke('get_ninja_options',{characterId:id});
    checks.push({ninja:detail.name,assets:detail.assets.length,options});
  }
  const se1=await invoke('get_resolved_ninja',{characterId:ninjaIds[1],awakeningStage:'AW1'});
  const se2=await invoke('get_resolved_ninja',{characterId:ninjaIds[1],awakeningStage:'AW2'});
  const rows1=se1.talent.flatMap(g=>g.rows), rows2=se2.talent.flatMap(g=>g.rows);
  await writeFile(join(evidence,'sesshomaru-awakenings.json'),JSON.stringify({AW1:se1,AW2:se2},null,2));
  assert.ok(rows1.some(r=>r.effect==='Final Damage'&&r.value==='+35%'));
  assert.ok(!rows2.some(r=>r.effect==='Final Damage'),'AW1 Final Damage is absent in AW2');
  assert.ok(!rows2.some(r=>r.effect==='Ignore Defense'),'AW1 Ignore Defense is absent in AW2');
  assert.ok(!se2.talent.some(g=>g.ability.stage==='AW1'));
  const eOptions=await invoke('get_equipment_builder_options');
  const aOptions=await invoke('get_accessory_builder_options');
  for(const [slug,expected] of [['legendary',['BASE','R2']],['warlord',['BASE','R5']]]){
    const pieces=eOptions.pieces.filter(p=>p.set_id===`equipment_set:${slug}`);
    assert.deepEqual([...new Set(pieces.map(p=>p.stage))].sort(),expected);
    assert.equal(pieces.length,16);assert.ok(pieces.every(p=>p.asset_id));
  }
  for(const [slug,expected] of [['legendary',['BASE','R1']],['warlord',['BASE','R1','R2']]]){
    const pieces=aOptions.pieces.filter(p=>p.set_id===`accessory_set:${slug}`);
    assert.deepEqual([...new Set(pieces.map(p=>p.stage))].sort(),expected);
    assert.equal(pieces.length,8*expected.length);assert.ok(pieces.every(p=>p.asset_id));
  }
  const total=(result,stat,op='ADD_PERCENT_POINTS')=>result.raw.summary.filter(r=>r.stat_id===`stat:${stat}`&&r.operation===op).reduce((sum,r)=>sum+r.value,0);
  for(const [stage,values] of [['BASE',{force:134000,chakra:134000,agility:138000,power:1140000,control_rate:30}],
                              ['R1',{force:160000,chakra:160000,agility:160000,power:1290000,control_rate:40}],
                              ['R2',{force:185000,chakra:185000,agility:185000,power:1405000,control_rate:55}]]){
    const loadout=Object.fromEntries(['headband','necklace','pendant','amulet','bangle','bracelet','gloves','ring'].map(slot=>[
      slot,{set_id:'accessory_set:warlord',piece_id:`accessory_piece:warlord_${slot}`,stage}]));
    const result=await invoke('evaluate_accessory_build',{loadout});
    assert.equal(result.complete,true);assert.equal(result.active_bonuses.length,5);
    assert.equal(total(result,'control_resistance'),70,'pair + full-set CC Resistance counted once');
    for(const [stat,value] of Object.entries(values))assert.equal(total(result,stat,stat==='control_rate'?'ADD_PERCENT_POINTS':'ADD_FLAT'),value,`${stage} ${stat}`);
    checks.push({accessory:'Warlord',stage,complete:true,CCResistance:70,summary:result.raw.summary});
  }
  for(const [stage,values] of [['BASE',{physical_attack:30000,physical_defense:60000,speed:30000,power:338000,agility:35000}],
                              ['R5',{physical_attack:71000,physical_defense:142000,speed:71000,power:865000,agility:61000}]]){
    const loadout=Object.fromEntries(['weapon','armor','headband','cloak','boots','belt'].map(slot=>[
      slot,{set_id:'equipment_set:warlord',piece_id:`equipment_piece:warlord_${slot==='weapon'?'kunai':slot}`,stage}]));
    const result=await invoke('evaluate_equipment_build',{loadout});
    assert.equal(result.complete,true);assert.equal(result.active_bonuses.length,3);
    for(const [stat,value] of Object.entries(values))assert.equal(total(result,stat,'ADD_FLAT'),value,`${stage} ${stat}`);
    assert.equal(total(result,'damage_rate'),stage==='R5'?75:60);
    checks.push({equipment:'Warlord',stage,complete:true,summary:result.raw.summary});
  }
  for(const stage of ['BASE','R1']){
    const loadout=Object.fromEntries(['headband','necklace','pendant','amulet','bangle','bracelet','gloves','ring'].map(slot=>[
      slot,{set_id:'accessory_set:legendary',piece_id:`accessory_piece:legendary_${slot}`,stage}]));
    const result=await invoke('evaluate_accessory_build',{loadout});
    assert.equal(result.active_bonuses.length,5);assert.equal(total(result,'damage_rate'),75);
    assert.equal(total(result,'final_damage'),stage==='BASE'?50:60);
    assert.equal(total(result,'attack'),stage==='BASE'?51:55);
    checks.push({accessory:'Legendary',stage,summary:result.raw.summary});
  }
  for(const stage of ['BASE','R2']){
    const loadout=Object.fromEntries(['weapon','armor','headband','cloak','boots','belt'].map(slot=>[
      slot,{set_id:'equipment_set:legendary',piece_id:`equipment_piece:legendary_${slot==='weapon'?'kunai':slot}`,stage}]));
    const result=await invoke('evaluate_equipment_build',{loadout});
    assert.equal(result.active_bonuses.length,3);assert.equal(total(result,'control_resistance'),35);
    assert.equal(total(result,'attack'),stage==='BASE'?33:37);
    assert.equal(total(result,'power','ADD_FLAT'),stage==='BASE'?850000:930000);
    checks.push({equipment:'Legendary',stage,summary:result.raw.summary});
  }
  if(process.env.UNLIMITED_NINJA_SMOKE_COMPARE==='1'){
    const capture=recipe=>invoke('capture_comparison',{source:{kind:'RECIPE',recipe,name:null,origin:'LIBRARY'}});
    const recipes=[
      [{type:'NINJA_BASE',character_id:ninjaIds[0],awakening_stage:'BASE'},
       {type:'NINJA_BASE',character_id:ninjaIds[1],awakening_stage:'AW2'}],
      [{type:'EQUIPMENT_SET',set_id:'equipment_set:warlord',stage:'BASE',weapon:'equipment_piece:warlord_kunai'},
       {type:'EQUIPMENT_SET',set_id:'equipment_set:warlord',stage:'R5',weapon:'equipment_piece:warlord_kunai'}],
      [{type:'ACCESSORY_SET',set_id:'accessory_set:warlord',stage:'BASE'},
       {type:'ACCESSORY_SET',set_id:'accessory_set:warlord',stage:'R2'}]
    ];
    for(const [ra,rb] of recipes){
      const a=await capture(ra),b=await capture(rb);
      const comparison=await invoke('evaluate_comparison',{request:{a,b}});
      assert.ok(comparison.a&&comparison.b&&comparison.differences);
      checks.push({comparison:comparison.a.domain,a:a.name,b:b.name,ok:true});
    }
    await page.getByRole('button',{name:/^(Compare|Comparar)$/}).click();
    await page.getByRole('heading',{name:/^(Compare|Comparar)$/,exact:true}).waitFor();
  }
  await writeFile(join(evidence,'desktop-smoke-report.json'),JSON.stringify({status:'PASS',checks},null,2));
  await writeFile(join(evidence,'startup-dom.txt'),await page.locator('body').innerText());
  await page.screenshot({path:join(evidence,'desktop.png'),fullPage:false});
  console.log(`PASS: ${checks.length} real desktop checks, all requested stages, media, and AW2 replacement. Executable: ${executable}`);
} finally {
  await browser?.close();
  if(child.exitCode===null){const end=once(child,'exit');child.kill();await end;}
  await writeFile(join(evidence,'desktop.log'),log);
}
