const {chromium}=require('../.tools/node_modules/playwright')
const assert=require('node:assert/strict')
const {pathToFileURL}=require('node:url')
const fs=require('node:fs')
;(async()=>{
const browser=await chromium.launch({channel:'msedge',headless:true})
try{
for(const width of [1440,1024,768,390,320]){
const page=await browser.newPage({viewport:{width,height:width<500?844:940},hasTouch:width<500,reducedMotion:width===320?'reduce':'no-preference'})
const errors=[]
page.on('pageerror',e=>errors.push(String(e)))
await page.goto(pathToFileURL('apps/website/index.html').href)
await page.screenshot({path:'benchmarks/web-'+width+'.png'})
assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
await page.click('#listen')
await page.keyboard.down('KeyA')
assert.equal(await page.locator('.key.on').count(),1)
await page.keyboard.up('KeyA')
await page.selectOption('#profile','2')
if(width<500)await page.locator('[aria-label=Space]').tap()
else await page.locator('[aria-label=Space]').click()
assert(await page.evaluate(()=>ctx.state==='running'&&bank.length===328&&index===2))
if(width===1440)for(let i=4;i<10;i++){
 await page.selectOption('#profile',String(i))
 await page.locator('[aria-label=Space]').click()
 assert(await page.evaluate(i=>index===i&&bank.length===328,i))
}
await page.locator('#level').focus()
await page.keyboard.down('KeyB')
assert.equal(await page.locator('.key.on').count(),0)
await page.keyboard.up('KeyB')
await page.locator('#next').click()
await page.waitForTimeout(200)
assert(await page.evaluate(()=>step>0))
if(width===1440){
assert.equal(await page.locator('a[download][href="downloads/Klavune-Setup.exe"]').count(),2)
assert.equal(await page.locator('a[href="https://apps.microsoft.com/detail/9N697DSJH6LM"]').count(),1)
}
assert.deepEqual(errors,[])
console.log('Passed',width)
await page.close()
}
}finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
