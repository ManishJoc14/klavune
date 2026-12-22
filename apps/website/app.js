'use strict'
const $=q=>document.querySelector(q)
const profiles=['Velvet','Obsidian','Crystal','Midnight','Black ABS', 'Black PBT', 'Blue', 'Brown', 'Panda', 'Hako Violet'],tones=['#b8d6ad','#dfb083','#95d2e4','#baaee6','#ead3ac','#acaabb','#92c9fc','#ce986a','#efa58b','#cab3ed']
const tags=['Soft and creamy','Deep thock','Crisp clack','Quiet and damped','Model · hollow linear','Model · dense linear','Model · double click','Model · light bump','Model · heavy tactile','WhiteFox recording']
const keys=new Map(),held=new Map(),last=new Map(),play=$('#play'),statusLine=$('small')
let ctx,master,scope,bank,index=0,raf,points
function prepare(){
 if(!ctx){
  ctx=new AudioContext({latencyHint:'interactive'})
  master=ctx.createGain();master.gain.value=+$('#level').value/100
  scope=ctx.createAnalyser();scope.fftSize=512;points=new Uint8Array(512)
  const limiter=ctx.createDynamicsCompressor()
  master.connect(limiter).connect(scope).connect(ctx.destination)
 }
 ctx.resume().catch(()=>statusLine.textContent='Audio unavailable. Check browser permissions.')
 if(bank)return
 const raw=Uint8Array.from(atob(banks[index]),c=>c.charCodeAt(0)),v=new DataView(raw.buffer)
 let pos=8
 bank=Array.from({length:328},()=>{
  const n=v.getUint32(pos,true);pos+=4
  const buf=ctx.createBuffer(1,n,48000),data=buf.getChannelData(0)
  for(let i=0;i<n;i++,pos+=2)data[i]=v.getInt16(pos,true)/32768
  return buf
 })
}
const reduce=matchMedia('(prefers-reduced-motion: reduce)')
function wave(){
 const canvas=$('canvas'),g=canvas.getContext('2d')
 cancelAnimationFrame(raf)
 const end=performance.now()+300
 function draw(){
  scope.getByteTimeDomainData(points);g.clearRect(0,0,160,50);g.strokeStyle=tones[index];g.lineWidth=2;g.beginPath()
  points.forEach((v,i)=>g.lineTo(i*160/512,25+(v-128)*.8));g.stroke()
  if(performance.now()<end&&!document.hidden)raf=requestAnimationFrame(draw)
 }
 if(!reduce.matches)draw()
}
const recordedKeys=[...Array.from('ABCDEFGHIJKLMNOPQRSTUVWXYZ',x=>'Key'+x),...Array.from('0123456789',x=>'Digit'+x),...'Delete AltLeft AltRight ControlLeft ControlRight CapsLock MetaLeft Insert Home End PageUp PageDown ArrowLeft ArrowUp ArrowRight ArrowDown ShiftLeft ShiftRight'.split(' '),...Array.from('0123456789',x=>'Numpad'+x)]
function sound(code,up=false){
 prepare()
 const category=code==='Space'?1:code==='Enter'?2:code==='Backspace'?3:code.startsWith('Shift')?4:code==='Tab'?5:code==='Escape'?6:code.startsWith('Arrow')?7:0
 const slot=recordedKeys.indexOf(code)
 const group=slot<0?category*2+Number(up):18+slot*2+Number(up)
 const variant=slot<0?((last.get(group)||0)+1+Math.floor(Math.random()*3))%4:1-(last.get(group)||0)
 last.set(group,variant)
 const src=ctx.createBufferSource(),gain=ctx.createGain()
 src.buffer=bank[slot<0?group*4+variant:72+slot*4+2*Number(up)+variant]
 src.playbackRate.value=.988+Math.random()*.024;gain.gain.value=up?.45:1
 src.connect(gain).connect(master);src.start();wave()
}
function tap(code){sound(code);const selected=index;setTimeout(()=>{if(index===selected&&!document.hidden)sound(code,true)},95)}
function select(i){
 index=i;bank=null;$('#profile').selectedIndex=i;document.documentElement.style.setProperty('--tone',tones[i])
 document.querySelectorAll('#choices button').forEach((b,j)=>b.setAttribute('aria-pressed',String(j===i)))
 tap('Space')
}
profiles.forEach((name,i)=>{
 $('#profile').add(new Option(name,i))
 const b=document.createElement('button');b.style.setProperty('--t',tones[i]);b.innerHTML='<i aria-hidden="true">'+name[0]+'</i>'+name+'<span>'+tags[i]+'</span>'
 b.setAttribute('aria-pressed',String(!i));b.onclick=()=>select(i);$('#choices').append(b)
})
$('#profile').onchange=e=>select(+e.target.value)
$('#level').oninput=e=>{if(master)master.gain.setTargetAtTime(+e.target.value/100,ctx.currentTime,.008)}
$('#listen').onclick=()=>{tap('KeyK');play.focus({preventScroll:true})}
$('#cap').onclick=()=>tap('Enter')
const rows=['Esc 1 2 3 4 5 6 7 8 9 0 - = Back Del','Tab Q W E R T Y U I O P [ ] \\','Caps A S D F G H J K L ; \' Enter','Shift Z X C V B N M , . / ShiftR ↑','Ctrl Win Alt Space AltR ← ↓ →']
const codes={Esc:'Escape',Del:'Delete',Back:'Backspace',Caps:'CapsLock',Shift:'ShiftLeft',ShiftR:'ShiftRight',Ctrl:'ControlLeft',Win:'MetaLeft',Alt:'AltLeft',AltR:'AltRight','←':'ArrowLeft','→':'ArrowRight','↑':'ArrowUp','↓':'ArrowDown','-':'Minus','=':'Equal','[':'BracketLeft',']':'BracketRight','\\':'Backslash',';':'Semicolon',"'":'Quote',',':'Comma','.':'Period','/':'Slash'}
function press(code,id){if(held.has(id))return;held.set(id,code);keys.get(code)?.classList.add('on');sound(code)}
function release(id){const code=held.get(id);if(!code)return;held.delete(id);keys.get(code)?.classList.remove('on');sound(code,true)}
for(const row of rows){
 const line=document.createElement('div');line.className='row'
 for(const name of row.split(' ')){
  const code=codes[name]||(/^[A-Z]$/.test(name)?'Key'+name:/^[0-9]$/.test(name)?'Digit'+name:name)
  const b=document.createElement('button');b.textContent=name.replace(/(Shift|Alt)R$/,'$1');b.className='key'+(name.length>1||code.startsWith('Arrow')?' mod':'')+(['Esc','Enter','Space'].includes(name)?' tone':'')
  b.style.setProperty('--u',({Back:1.55,Tab:1.5,Caps:1.75,Enter:2.25,Shift:2.25,ShiftR:1.75,Space:7,Ctrl:1.5,Alt:1.5,AltR:1.5})[name]||1)
  if(['[',']','\\',';',"'","/",'ShiftR','Win','AltR'].includes(name))b.dataset.hide=''
  b.tabIndex=-1;b.setAttribute('aria-label',code)
  b.onpointerdown=e=>{if(e.button)return;e.preventDefault();play.focus({preventScroll:true});b.setPointerCapture(e.pointerId);press(code,e.pointerId)}
  b.onpointerup=b.onlostpointercapture=b.onpointercancel=e=>release(e.pointerId)
  b.onclick=e=>{if(!e.detail)tap(code)}
  line.append(b);keys.set(code,b)
 }
 $('.board').append(line)
}
play.onfocus=()=>statusLine.textContent='Listening here. Tab away to stop.'
play.onkeydown=e=>{if(e.target!==play||e.ctrlKey||e.metaKey||e.altKey||e.code==='Tab'||(!keys.has(e.code)&&!recordedKeys.includes(e.code)))return;if(e.code==='Space'||e.code.startsWith('Arrow'))e.preventDefault();if(!e.repeat)press(e.code,e.code)}
play.onkeyup=e=>release(e.code)
function clear(){held.clear();keys.forEach(k=>k.classList.remove('on'));statusLine.textContent='Click a key or focus the keyboard to play.'}
play.onblur=window.onblur=clear
const scenes=[['Start with your laptop.','The keys you already know. No new hardware required.'],['Pick a switch.','Choose Velvet in the tray and set a comfortable volume.'],['Inside the switch.','The cap drives the stem down. The spring compresses. A short impact excites the housing, then the stem taps back on release.'],['Hear the difference.','The same key now has a soft landing and a lighter return.'],['Take it across apps.','Move from code to the browser, a terminal, a document or a message. The sound follows.'],['Close the window.','The controls fold away. Open Klavune from the tray whenever you want a change.']]
$('.mini').innerHTML='<i></i>'.repeat(30)
let step=-1
function scene(n){
 if(n===step)return
 step=n;$('.stage').dataset.step=n;$('#phase').textContent=(n+1)+' / 6';$('#scene').textContent=scenes[n][0];$('#detail').textContent=scenes[n][1];$('.screen').textContent=['','Velvet','','K','Code  /  Web  /  Chat',''][n];$('#next').textContent=n===5?'Start again':'Next scene'
 if(n===4&&!reduce.matches){
  const screen=$('.screen')
  const names=['Code editor','Browser','Terminal','Document','Messages']
  names.forEach((name,i)=>setTimeout(()=>{if(step===4&&!document.hidden){screen.textContent=name;screen.animate([{opacity:.5},{opacity:1}],{duration:180})}},i*550))
 }
 if(n===2&&!reduce.matches)for(const [q,y,scale] of [['i',115,1],['b',100,1],['em',35,.3]])$('.switch '+q).animate([{transform:'none'},{transform:'translateY('+y+'px) scaleY('+scale+')',offset:.57},{transform:'none'}],{duration:1350,delay:500,easing:'ease-in-out'})
}
const compact=matchMedia('(max-height:600px)')
function scrollScene(){if(reduce.matches||compact.matches)return;const r=$('#story').getBoundingClientRect();scene(Math.max(0,Math.min(5,Math.floor(-r.top/(r.height-innerHeight)*6))))}
scene(0);scrollScene();addEventListener('scroll',scrollScene,{passive:true})
$('#next').onclick=()=>{const n=(step+1)%6;if(reduce.matches||compact.matches)scene(n);else scrollTo(0,$('#story').offsetTop+(n+.1)/6*($('#story').offsetHeight-innerHeight))}
const faq=[
 ['Which keyboards and apps work?','Klavune targets Windows 11 and 10 x64. Laptop and external keyboards use Windows Raw Input. Standard apps such as VS Code should work. Secure desktops and protected applications may restrict events. Windows 10 is unverified.'],
 ['Can I use Bluetooth headphones?','Choose them in Audio output. Bluetooth can add delay. If disconnected, check the output, reconnect audio and resume.'],
 ['Does Klavune record what I type?','No. The desktop app tracks held keys briefly for repeats and releases. It works offline. This demo responds to physical typing only with the keyboard focused.'],
 ['Can I mute specific apps?','Enter executable names such as notepad.exe in settings, separated by commas, and select Save.'],
 ['Can I add custom sounds?','This preview includes ten recording-based profiles including five switch models. The desktop preview can load a prepared custom bank. There is no built-in WAV importer.'],
 ['How much memory does it use?','See the measurements above for a short Windows 11 test. Memory varies with your output device and settings.'],

 ['How do I uninstall it?','Exit from the tray and remove Klavune in Windows Settings under Apps.']]
for(const [q,a] of faq){const d=document.createElement('details');d.innerHTML='<summary>'+q+'</summary><p>'+a+'</p>';$('#faq').append(d)}
$('#stats').textContent=metrics
$('#version').textContent='Windows x64 · Free · Microsoft Store download available after approval'
