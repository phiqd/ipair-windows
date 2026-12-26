/* chạy trang trong chế độ app Windows, phần Bluetooth của Windows là giả lập qua window.ipc */
const {chromium}=require('playwright'),fs=require('fs');
const NJ=fs.readFileSync(__dirname+'/../src/native.js','utf8'), HTML=fs.readFileSync(__dirname+'/../web/index.html','utf8');
const bad=[];const ok=(n,v,x='')=>{console.log((v?'ok  ':'SAI ')+n,x);if(!v)bad.push(n)};
const CHIP=()=>{ const NUS='6e400001-b5a3-f393-e0a9-e50e24dcca9e',U=k=>'6e40000'+k+'-b5a3-f393-e0a9-e50e24dcca9e',AE=k=>'0000ae0'+k+'-0000-1000-8000-00805f9b34fb';
  const hx=s=>[...new TextEncoder().encode(s)].map(b=>b.toString(16).padStart(2,'0')).join('');
  const C=window.CHIP={log:[],on:{},linked:null,power:'on',failN:0,lines:[],
    say(id,l){C.send({t:'ntf',id,s:NUS,ch:U(3),d:hx(l+'\n')})}, send(m){setTimeout(()=>window.__ipn(m),1)},
    adv(id,n,r=-50){C.on[id]={n,r}}, off(id){delete C.on[id]},
    drop(){const id=C.linked;C.linked=null;C.send({t:'gone',id})}, setPower(v){C.power=v;C.send({t:'power',v})}};
  setInterval(()=>{if(C.power==='on'&&!C.linked)for(const id in C.on)C.send({t:'adv',id,...C.on[id]})},200);
  window.ipc={postMessage(s){const m=JSON.parse(s);C.log.push(m.c+(m.id?' '+m.id:''));const re=(v,e)=>m.i&&setTimeout(()=>window.__ipn(e?{t:'res',i:m.i,e}:{t:'res',i:m.i,v:v??null}),m.c==='connect'?250:2);
    if(m.c==='hello')return C.send({t:'power',v:C.power}); if(m.c==='btset'){C.set=1;return}
    if(m.c==='connect'){if(C.failN>0){C.failN--;return re(null,'unreachable')}if(!C.on[m.id])return re(null,'off');C.linked=m.id;const lo=/Update/.test(C.on[m.id].n);return re({sv:[...(lo?[]:[{u:NUS,ch:[{u:U(2),p:12},{u:U(3),p:16}]}]),{u:AE(0),ch:[{u:AE(1),p:12},{u:AE(2),p:16}]}]})}
    if(m.c==='disconnect'){C.linked=null;return re()}
    if(m.c==='write'&&m.s===NUS){const t=m.d.match(/../g).map(h=>String.fromCharCode(parseInt(h,16))).join('');C.lb=(C.lb||'')+t;let i;while((i=C.lb.indexOf('\n'))>=0){const l=C.lb.slice(0,i);C.lb=C.lb.slice(i+1);C.lines.push(l);
      if(l==='INFO')C.say(m.id,'INFO fw=V2.14.1 proto=1 model='+(C.model||'pro')+' find=1 eqf=1 ld=1');if(l==='GET'){C.say(m.id,'P name=eq1_g v=3');C.say(m.id,'P name=eq_en v=1')}if(l==='STATUS')C.say(m.id,'ST state=A2DP mac=AA name="Loa Phòng Khách" rssi=-50 ipod=NEW');
      /* như firmware thật: SET được thì máy tự lưu, lệnh SAVE bị từ chối */
      if(l.startsWith('SET ')){const [,n,v]=l.split(' ');C.say(m.id,'P name='+n+' v='+v);C.say(m.id,'OK SET name='+n)}
      if(l==='SAVE')C.say(m.id,'ERR SAVE reason='+(C.saveErr||'denied'));
      /* từ firmware V2.16.0: khách bấm ngắt thì máy tắt BLE và tự ngắt; máy cũ báo denied */
      if(l==='BLE OFF'){if(C.old)C.say(m.id,'ERR BLE reason=denied');else{C.off(m.id);setTimeout(()=>C.drop(),120)}}}}
    re()}}; };
(async()=>{const b=await chromium.launch();
const mk=async(w=1180,h=720,o={})=>{const p=await(await b.newContext({viewport:{width:w,height:h},...o})).newPage();p.on('pageerror',e=>ok('lỗi trang',0,e.message));
  await p.route('**/*',r=>{const u=new URL(r.request().url());if(u.host==='ipair.localhost')return u.pathname==='/'?r.fulfill({contentType:'text/html',body:HTML,headers:{'content-security-policy':"default-src 'self' data: blob:; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src https: data: blob:; object-src 'none'; base-uri 'none'"}}):u.pathname.startsWith('/fonts/')?r.fulfill({contentType:'font/woff2',body:fs.readFileSync(__dirname+'/../web'+u.pathname)}):r.fulfill({status:404,body:''});return r.abort()});
  p.on('console',m=>{if(/Content Security|Refused/.test(m.text()))ok('CSP',0,m.text())});
  await p.addInitScript(CHIP);await p.addInitScript(NJ);await p.goto('https://ipair.localhost/');await p.waitForTimeout(500);return p};
const V=(p,s)=>p.isVisible(s), T=(p,s)=>p.textContent(s), W=(p,ms)=>p.waitForTimeout(ms), app=p=>p.evaluate(()=>S.link==='ble');
const dir=process.env.SHOT;
await Promise.all([
 (async()=>{const p=await mk();await p.evaluate(()=>{CHIP.old=true});ok('A chữ đang tìm',/Looking for your device/.test(await T(p,'#natT')));ok('A không nút Connect',!await V(p,'#btnFind')&&!await V(p,'#btnRe')&&!await V(p,'#noBle'));
  ok('A bước 3',/connects by itself/.test(await T(p,'#steps')));if(dir)await p.screenshot({path:dir+'/n_look.png'});
  await p.evaluate(()=>CHIP.adv('A','iPair - 1A2B'));const t=Date.now();await p.waitForSelector('#scrApp:not(.hidden)',{state:'attached',timeout:6000});ok('A tự nối',true,(Date.now()-t)+' ms sau khi phát');await W(p,1500);
  ok('A nhận iPair Pro',/iPair Pro/.test(await p.title()),await p.title());ok('A có tên loa',/Loa Phòng Khách/.test(await T(p,'#pgHome')));
  ok('A gửi lệnh',await p.evaluate(()=>['INFO','GET','STATUS'].every(x=>CHIP.lines.includes(x))));
  /* rút ra: về màn hình tìm; cắm lại: tự nối */
  await p.evaluate(()=>{CHIP.off('A');CHIP.drop()});await W(p,500);ok('A mất nối về tìm',await V(p,'#natSt')&&!await app(p));
  await W(p,7000);await p.evaluate(()=>CHIP.adv('A','iPair - 1A2B'));await p.waitForSelector('#scrApp:not(.hidden)',{state:'attached',timeout:6000});ok('A tự nối lại',true);
  /* tự ngắt: không được tự nối lại ngay */
  await W(p,1200);await p.click('[data-tab=pgSet]');await p.click('#bLeave');await W(p,4000);ok('A ngắt rồi đứng yên',!await app(p));ok('A có nút nối lại',/Reconnect iPair - 1A2B/.test(await T(p,'#natL')),await T(p,'#natL'));if(dir)await p.screenshot({path:dir+'/n_left.png'});
  await p.click('#natL button');await p.waitForSelector('#scrApp:not(.hidden)',{state:'attached',timeout:4000});ok('A bấm nối lại',true);
  await W(p,800);await p.click('[data-tab=pgSet]');await p.click('#bLeave');await p.evaluate(()=>CHIP.off('A'));await W(p,10800);ok('A tắt phát thì quên lần ngắt',/Looking/.test(await T(p,'#natT'))&&await V(p,'#natSt'));
  await p.evaluate(()=>CHIP.adv('A','iPair - 1A2B'));await p.waitForSelector('#scrApp:not(.hidden)',{state:'attached',timeout:6000});ok('A giữ nút lại thì tự nối',true)})(),
 (async()=>{const p=await mk();await p.evaluate(()=>{CHIP.adv('A','iPair - 1A2B',-70);CHIP.adv('B','iPair - 9F00',-40);CHIP.adv('C','Loa khác')});await W(p,3500);
  ok('B hai máy: không tự nối',!await app(p));ok('B danh sách 2 máy',await p.locator('#natL button').count()===2,await p.locator('#natL button').allTextContents());if(dir)await p.screenshot({path:dir+'/n_two.png'});
  await p.click('#natL button:has-text("9F00")');await p.waitForSelector('#scrApp:not(.hidden)',{state:'attached',timeout:4000});ok('B nối đúng máy chọn',await p.evaluate(()=>CHIP.linked)==='B')})(),
 (async()=>{const p=await mk();await p.evaluate(()=>CHIP.setPower('off'));await W(p,300);ok('C tắt Bluetooth',await V(p,'#noBle')&&/Bluetooth is off/.test(await T(p,'#nbT'))&&!await V(p,'#natSt'));if(dir)await p.screenshot({path:dir+'/n_off.png'});
  await p.click('#nbS');ok('C mở cài đặt',await p.evaluate(()=>CHIP.set)===1);await p.evaluate(()=>{CHIP.setPower('on');CHIP.failN=2;CHIP.adv('A','iPair - 1A2B')});
  await p.waitForSelector('#scrApp:not(.hidden)',{state:'attached',timeout:12000});ok('C bật lại, lỗi 2 lần vẫn tự nối',true);ok('C không báo lỗi',!/Could not/.test(await T(p,'#toast')))})(),
 (async()=>{const p=await mk();await p.evaluate(()=>CHIP.adv('A','iPair Update'));await p.waitForSelector('#upd:not(.hidden)',{timeout:6000});ok('D máy đang cập nhật dở: tự mở màn hình cập nhật',true);
  ok('D chữ',/continues by itself/.test(await T(p,'#updWarn')));await W(p,400);await p.click('#updClose');await W(p,3500);ok('D đóng rồi không bật lại',!await V(p,'#upd'));ok('D nút nối lại',/iPair Update/.test(await T(p,'#natL')));
  await p.click('#natL button');await p.waitForSelector('#upd:not(.hidden)',{timeout:4000});ok('D bấm lại mở được',true)})(),
 (async()=>{/* nối lại trong lúc cập nhật iPair: chip khởi động lại, cùng địa chỉ, tên khác */const p=await mk();await p.evaluate(()=>{CHIP.model='std';CHIP.adv('A','iPair - 1A2B')});await p.waitForSelector('#scrApp:not(.hidden)',{state:'attached',timeout:6000});await W(p,1000);
  const r=await p.evaluate(async()=>{UPD.on=true;$('upd').classList.remove('hidden');let boot=false;const sent=[];JLO.session=async()=>({needBoot:!boot,mandatory:boot,double:false});JLO.transfer=async()=>{};
   JLO.cmd=async(op,pl)=>{if(op===0x0B){sent.push([...pl].join());boot=true;CHIP.off('A');setTimeout(()=>CHIP.drop(),150);setTimeout(()=>CHIP.adv('A','iPair Update'),3000);return []}if(op===0xE6)return[boot?0:128];if(op===0xE1)return[];return[0]};
   JLO.onEv=(t,d)=>UPD.onEv(t,d);const t0=Date.now();await JLO.start(new Uint8Array(99),w=>UPD.getLink(w));return{ms:Date.now()-t0,name:UPD.dev.name,fast:CHIP.log.filter(x=>x.startsWith('fast')).length,ask:!!UPD.want}});
  ok('E cập nhật iPair tự nối lại',r.ms<12000&&!r.ask&&r.fast>=2,JSON.stringify(r));await W(p,300);ok('E còn ở màn hình cập nhật',await V(p,'#upd'))})(),
 (async()=>{const p=await mk(1180,720,{colorScheme:'dark'});await p.click('[data-lang=vi]');await W(p,200);ok('F tiếng Việt',/Đang tìm thiết bị/.test(await T(p,'#natT'))&&/App tự kết nối/.test(await T(p,'#steps')));if(dir)await p.screenshot({path:dir+'/n_vi_dark.png'});
  ok('F không còn nút xem thử',await p.locator('[data-demo]').count()===0);await p.evaluate(()=>startDemo('pro'));await W(p,1500);await p.evaluate(()=>CHIP.adv('A','iPair - 1A2B'));await W(p,3000);ok('F đang xem thử thì không chen ngang',await p.evaluate(()=>S.link)==='demo')})(),
 (async()=>{const p=await mk(420,640);const s=await p.evaluate(()=>document.documentElement.scrollHeight-innerHeight);ok('G cửa sổ nhỏ',s<=0,'cuộn '+s);if(dir)await p.screenshot({path:dir+'/n_small.png'});
  const q=await mk(1180,560);ok('G cửa sổ thấp',await q.evaluate(()=>document.documentElement.scrollHeight-innerHeight)<=0)})(),
 (async()=>{const p=await mk();await p.evaluate(()=>AUTO.since=Date.now()-31000);await W(p,700);ok('H nhắc khi lâu chưa thấy',/Not found yet/.test(await T(p,'#support')));if(dir)await p.screenshot({path:dir+'/n_late.png'});ok('H phông chữ',await p.evaluate(()=>document.fonts.check('600 16px "Be Vietnam Pro"')))})(),
 (async()=>{/* firmware V2.16.0: bấm ngắt là máy tắt BLE; tên theo thiết bị */const p=await mk();await p.evaluate(()=>CHIP.adv('A','iPair Pro - 1A2B'));await p.waitForSelector('#scrApp:not(.hidden)',{state:'attached',timeout:6000});ok('I nối được tên iPair Pro - XXXX',true);await W(p,1200);
  await p.click('[data-tab=pgSet]');const t=Date.now();await p.click('#bLeave');await p.waitForSelector('#scrConnect:not(.hidden)',{timeout:3000});ok('I đã gửi BLE OFF',await p.evaluate(()=>CHIP.lines.includes('BLE OFF')),(Date.now()-t)+' ms');
  ok('I không báo mất kết nối',!/Lost|support/.test(await T(p,'#toast')),await T(p,'#toast'));await W(p,3000);ok('I đứng ở màn hình tìm',!await app(p)&&/Looking/.test(await T(p,'#natT'))&&!await V(p,'#natL'));
  await p.evaluate(()=>CHIP.adv('A','iPair Pro - 1A2B'));await p.waitForSelector('#scrApp:not(.hidden)',{state:'attached',timeout:6000});ok('I giữ nút lại thì tự nối',true);await W(p,800);
  /* máy im luôn (mất lệnh): app vẫn thoát */await p.evaluate(()=>{CHIP.say=()=>{};CHIP.drop=()=>{}});await p.click('[data-tab=pgSet]');const t2=Date.now();await p.click('#bLeave');await p.waitForSelector('#scrConnect:not(.hidden)',{timeout:4000});ok('I máy không trả lời vẫn thoát',Date.now()-t2<2500,(Date.now()-t2)+' ms')})(),
 (async()=>{/* chỉnh âm thanh: máy tự lưu, không được báo "can't save"; lỗi ghi thật thì vẫn báo */const p=await mk();await p.evaluate(()=>CHIP.adv('A','iPair - 1A2B'));await p.waitForSelector('#scrApp:not(.hidden)',{state:'attached',timeout:6000});await W(p,2500);
  const edit=()=>p.evaluate(()=>{send('SET eq1_g 4');dirty()});await edit();await W(p,3100);
  ok('J đã gửi SAVE',await p.evaluate(()=>CHIP.lines.includes('SAVE')));ok('J hiện Saved',await T(p,'#saveMsg')==='Saved',await T(p,'#saveMsg'));ok('J không báo nhầm',!/can’t save/.test(await T(p,'#toast')),await T(p,'#toast'));
  await edit();ok('J chỉnh tiếp vẫn hiện Editing',/Editing/.test(await T(p,'#saveMsg')));await W(p,3100);ok('J lưu lần 2',await T(p,'#saveMsg')==='Saved');
  await p.evaluate(()=>{CHIP.saveErr='vm'});await edit();await W(p,3100);ok('J lỗi ghi thật vẫn báo',/can’t save/.test(await T(p,'#toast')))})(),
]);
console.log(bad.length?'CÓ LỖI: '+bad.join('; '):'TẤT CẢ OK');await b.close()})()
