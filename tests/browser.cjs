'use strict';
const {chromium}=require('playwright');
const assert=require('node:assert/strict');
const {spawn}=require('node:child_process');
const fs=require('node:fs');
const path=require('node:path');
const os=require('node:os');
const key='phivital-browser-test-key-369-00000000';
const port=Number(process.env.PHIVITAL_TEST_PORT||18369);
const base=`http://127.0.0.1:${port}`;
const binary=process.env.PHIVITAL_BIN||path.resolve('target/debug/phivital'+(process.platform==='win32'?'.exe':''));
const directory=fs.mkdtempSync(path.join(os.tmpdir(),'phivital-browser-'));
const child=spawn(binary,['demo','--data',directory,'--port',String(port)],{env:{...process.env,PHIVITAL_TOKEN:key},stdio:['ignore','pipe','pipe']});
let output='';child.stdout.on('data',b=>output+=b);child.stderr.on('data',b=>output+=b);
const delay=ms=>new Promise(r=>setTimeout(r,ms));
async function api(route,body){const r=await fetch(base+'/api/v1/'+route,{method:body?'POST':'GET',headers:{'x-phivital-token':key,'content-type':'application/json'},body:body?JSON.stringify(body):undefined});assert.equal(r.status,200,await r.clone().text());return r.json();}
(async()=>{
 let browser;const results=[];const errors=[];const external=[];
 try{
  let ready=false;for(let i=0;i<300;i++){try{await api('snapshot');ready=true;break;}catch{if(child.exitCode!==null)throw Error(output);await delay(100);}}assert(ready,'service startup');
  browser=await chromium.launch({headless:true,...(process.env.CHROMIUM_PATH?{executablePath:process.env.CHROMIUM_PATH}:{}),args:['--no-sandbox']});
  fs.mkdirSync('test-results',{recursive:true});
  await api('entities',{id:'external-layout-boundary',session:'layout-1',version:'1',parent_session:null,kind:'AUTONOMOUS_AGENT',activity:'ACTIVE',workload:'INFERENCE',embodied:false});
  await api('observations',{schema_version:1,id:'layout-latency-1',evidence_id:'ev-layout-latency-1',entity:'external-layout-boundary',session:'layout-1',vital:'circulatory.latency',metric:'primary',value:1000000000,unit:'ms',timestamp_ms:Date.now(),interval_ms:1000,sequence:1,quality:'GOOD',evidence_class:'SELF_REPORTED',provenance:{source:'layout-fixture',method:'bounded-value-ui-check',reference:'local:synthetic-fixture'},uncertainty:null,applicable:true});
  for(const [width,height] of [[1440,1000],[768,1024],[390,844],[320,740]]){
   const context=await browser.newContext({viewport:{width,height},reducedMotion:'reduce'});
   await context.route('**/*',route=>{const url=new URL(route.request().url());if(url.origin!==base){external.push(url.href);return route.abort();}return route.continue();});
   const page=await context.newPage();page.on('pageerror',e=>errors.push(e.message));
   await page.goto(base+'/#key='+key);await page.locator('main h1').waitFor();
   for(let station=0;station<9;station++){
    await page.locator(`[data-station="${station}"]`).click();await page.waitForFunction(()=>document.querySelector('main h1')?.textContent.length>0);
    assert(await page.locator('main h1').isVisible(),`station ${station} at ${width}`);
    const layout=await page.evaluate(()=>({viewport:innerWidth,content:document.documentElement.scrollWidth}));assert(layout.content<=layout.viewport+1,`horizontal overflow ${JSON.stringify(layout)} station ${station}`);
   }
   await page.locator('[data-station="0"]').click();
   await page.locator('[data-vital="cognitive.execution"]').click();assert(await page.locator('dialog').isVisible());await page.keyboard.press('Escape');assert.equal(await page.locator('dialog').isVisible(),false);
   await page.locator('#theme').click();assert.equal(await page.locator('html').getAttribute('data-theme'),'light');await page.locator('#theme').click();
   await page.locator('#entity').selectOption('external-layout-boundary');
   assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1),'maximum legal latency must wrap');
   await page.locator('#entity').selectOption('arc-369');
   await page.screenshot({path:`test-results/observatory-${width}.png`,fullPage:true});
   await context.setOffline(true);assert(await page.locator('main h1').isVisible());await context.setOffline(false);
   results.push({viewport:[width,height],stations:9,overflow:false,large_numeric_boundaries:true,dialog:true,themes:true,reduced_motion:true,external_requests_blocked:true});await context.close();
  }
  const context=await browser.newContext({viewport:{width:1280,height:900}});const page=await context.newPage();
  await page.goto(base+'/#key='+key);await page.locator('main h1').waitFor();await page.locator('[data-station="5"]').click();await page.locator('#recovery-action').selectOption('RESTART');
  await page.locator('[data-action="stall-worker"]').click();await delay(1200);
  await page.locator('[data-action="deny-recovery"]').click();await page.waitForFunction(()=>document.querySelector('#toast').textContent.includes('DENIED'));
  await page.locator('#recovery-action').selectOption('RESTART');await page.locator('[data-action="authorize"]').click();await page.waitForFunction(()=>!document.querySelector('[data-action="execute"]').disabled);
  await page.locator('[data-action="execute"]').click();await page.waitForFunction(()=>document.querySelector('#toast').textContent.includes('VERIFIED'));
  assert((await api('snapshot')).recovery_receipts.some(r=>r.outcome==='VERIFIED'));results.push({browser_owned_worker_recovery:'VERIFIED',unauthorized_recovery:'DENIED'});
  await page.locator('[data-station="6"]').click();
  for(const [action,extension] of [['export','.jsonl'],['export-report','.md']]){const pending=page.waitForEvent('download');await page.locator(`[data-action="${action}"]`).click();const download=await pending;assert(download.suggestedFilename().endsWith(extension));}results.push({browser_ledger_and_readable_exports:'VERIFIED'});
  await page.locator('[data-station="8"]').click();await page.locator('[data-scenario="thermal"]').click();await page.locator('[data-action="run-scenario"]').click();await page.waitForFunction(()=>document.querySelector('#toast').textContent.includes('Scenario complete'),{timeout:30000});
  await page.locator('[data-station="3"]').click();assert(await page.locator('.organ-map').isVisible());results.push({scenario_controls:'VERIFIED',thermal_inspector:'VERIFIED'});
  assert.equal((await api('snapshot')).last_error,null);assert.deepEqual(errors,[]);assert.deepEqual(external,[]);fs.writeFileSync('test-results/browser-report.json',JSON.stringify({results,errors,external},null,2));console.log(JSON.stringify({browser_checks:results,errors,external},null,2));
 }finally{
  if(browser)await browser.close();try{await api('service/stop',{});}catch{}for(let i=0;i<100&&child.exitCode===null;i++)await delay(100);if(child.exitCode===null)child.kill();fs.rmSync(directory,{recursive:true,force:true});
 }
})().catch(e=>{console.error(e);console.error(output);process.exitCode=1;});
