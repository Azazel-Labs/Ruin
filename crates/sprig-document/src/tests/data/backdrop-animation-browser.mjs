// Rebuild this oracle with an isolated headless Chrome; no npm packages are required.
import {spawn} from 'node:child_process';
import {readFile, writeFile, mkdtemp} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join, dirname} from 'node:path';
import {fileURLToPath} from 'node:url';

const dir = dirname(fileURLToPath(import.meta.url));
const profile = await mkdtemp(join(tmpdir(), 'sprig-backdrop-'));
const browser = spawn(process.env.SPRIG_CHROME || 'C:/Program Files/Google/Chrome/Application/chrome.exe', [
  '--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check',
  `--user-data-dir=${profile}`, '--remote-debugging-port=0', 'about:blank'
], {windowsHide:true, stdio:'ignore'});
let socket, call;
try {
  let port;
  for (let i=0; i<200; i++) {
    try { port=(await readFile(join(profile,'DevToolsActivePort'),'utf8')).split('\n')[0]; break; }
    catch { await new Promise(r=>setTimeout(r,100)); }
  }
  if (!port) throw Error('Chrome did not expose its test endpoint');
  const pages = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
  socket = new WebSocket(pages.find(p=>p.type==='page').webSocketDebuggerUrl);
  await new Promise((resolve,reject)=>{socket.onopen=resolve;socket.onerror=reject;});
  const pending = new Map(); let id=0;
  socket.onmessage=e=>{
    const data=JSON.parse(e.data);
    if(data.id){const p=pending.get(data.id);pending.delete(data.id);data.error?p.reject(Error(JSON.stringify(data.error))):p.resolve(data.result);}
  };
  call=(method,params={})=>new Promise((resolve,reject)=>{
    const key=++id;pending.set(key,{resolve,reject});socket.send(JSON.stringify({id:key,method,params}));
  });
  await call('Page.enable');
  const {frameTree} = await call('Page.getFrameTree');
  const html=await readFile(join(dir,'backdrop-animation-browser.html'),'utf8');
  await call('Page.setDocumentContent',{frameId:frameTree.frame.id,html});
  const result=await call('Runtime.evaluate',{expression:'capture()',returnByValue:true});
  if (result.exceptionDetails) throw Error(JSON.stringify(result.exceptionDetails));
  const rows=result.result.value;
  const version=await call('Browser.getVersion');
  await writeFile(join(dir,'backdrop-animation-browser.tsv'),rows.map(r=>r.join('\t')).join('\n')+'\n');
  await writeFile(join(dir,'backdrop-animation-browser.json'),JSON.stringify({version,cases:rows.length},null,2)+'\n');
  console.log(version.product, rows.length, 'computed backdrop-filter values captured');
} finally {
  if(call) await call('Browser.close').catch(()=>{});
  if(socket) socket.close();
  if(!call) browser.kill();
}
