const {app,BrowserWindow,WebContentsView,ipcMain,shell}=require('electron');
const path=require('node:path');
let win,tabs=[],activeId=null,nextId=1;
const BAR=116,HOME='pnoira://newtab';
const send=(c,d)=>{if(win&&!win.isDestroyed())win.webContents.send(c,d)};
const snapshot=()=>tabs.map(t=>({id:t.id,title:t.title,url:t.url,loading:t.loading}));
const emit=()=>send('tabs:changed',{tabs:snapshot(),activeTabId:activeId});
const active=()=>tabs.find(t=>t.id===activeId);
function resize(){if(!win)return;const [w,h]=win.getContentSize();for(const t of tabs)if(t.view)t.view.setBounds({x:0,y:BAR,width:w,height:Math.max(0,h-BAR)})}
function normalize(v){v=String(v||'').trim();if(!v)return HOME;if(/^(https?:|about:)/i.test(v))return v;if(/^(localhost|127\\.0\\.1)(:\\d+)?(\\/|$)/i.test(v))return 'http://'+v;if(/^[^\\s.]+\\.[^\\s]+/.test(v)&&!v.includes(' '))return 'https://'+v;return 'https://www.google.com/search?q='+encodeURIComponent(v)}
function state(t){const wc=t?.view?.webContents;return{id:t?.id,url:t?.url||HOME,canGoBack:!!wc?.canGoBack(),canGoForward:!!wc?.canGoForward(),loading:!!t?.loading}}
function activate(id){const t=tabs.find(x=>x.id===id);if(!t)return;activeId=id;for(const x of tabs)if(x.view)x.view.setVisible(x.id===id);send('navigation:state',state(t));emit()}
function bind(t){const wc=t.view.webContents;wc.on('did-start-loading',()=>{t.loading=true;emit()});wc.on('did-stop-loading',()=>{t.loading=false;t.url=wc.getURL();t.title=wc.getTitle()||t.url;send('navigation:state',state(t));emit()});wc.on('page-title-updated',(_e,title)=>{t.title=title;emit()});wc.on('did-navigate',(_e,url)=>{t.url=url;send('navigation:state',state(t));emit()});wc.on('did-navigate-in-page',(_e,url)=>{t.url=url;send('navigation:state',state(t));emit()});wc.on('render-process-gone',()=>{t.loading=false;t.title='Page crashed';emit()});wc.setWindowOpenHandler(({url})=>{const n=create(url);activate(n.id);return{action:'deny'}});wc.on('will-navigate',(e,url)=>{if(!/^(https?:|about:)/i.test(url))e.preventDefault()})}
function create(url=HOME){const t={id:nextId++,title:'New tab',url,loading:false,view:null};if(url!==HOME){t.view=new WebContentsView({webPreferences:{nodeIntegration:false,contextIsolation:true,sandbox:true,webSecurity:true}});win.contentView.addChildView(t.view);bind(t);t.view.webContents.loadURL(normalize(url)).catch(()=>{})}tabs.push(t);resize();emit();return t}
function makeWindow(){win=new BrowserWindow({width:1360,height:900,minWidth:960,minHeight:640,backgroundColor:'#101114',title:'PNOIRA',webPreferences:{preload:path.join(__dirname,'preload.js'),nodeIntegration:false,contextIsolation:true,sandbox:true}});win.loadFile(path.join(__dirname,'index.html'));win.on('resize',resize);win.on('closed',()=>{win=null;tabs=[];activeId=null})}
app.whenReady().then(()=>{makeWindow();const first=create();activate(first.id);app.on('activate',()=>{if(!BrowserWindow.getAllWindows().length)makeWindow()})});
app.on('window-all-closed',()=>{if(process.platform!=='darwin')app.quit()});
ipcMain.handle('tabs:list',()=>({tabs:snapshot(),activeTabId:activeId}));
ipcMain.handle('tabs:new',(_e,url)=>{const t=create(url||HOME);activate(t.id);return{id:t.id}});
ipcMain.handle('tabs:activate',(_e,id)=>activate(Number(id)));
ipcMain.handle('tabs:close',(_e,id)=>{const i=tabs.findIndex(t=>t.id===Number(id));if(i<0)return;const [t]=tabs.splice(i,1);if(t.view&&!t.view.webContents.isDestroyed())t.view.webContents.close();if(activeId===t.id){const n=tabs[Math.max(0,i-1)]||tabs[0]||create();activate(n.id)}emit()});
ipcMain.handle('tabs:duplicate',(_e,id)=>{const t=tabs.find(x=>x.id===Number(id));const n=create(t?.url||HOME);activate(n.id)});
ipcMain.handle('navigation:go',(_e,value)=>{const t=active();if(!t)return;const url=normalize(value);if(url===HOME){if(t.view){win.contentView.removeChildView(t.view);t.view.webContents.close();t.view=null}t.url=HOME;t.title='New tab';t.loading=false;send('navigation:state',state(t));emit();return}if(!t.view){t.view=new WebContentsView({webPreferences:{nodeIntegration:false,contextIsolation:true,sandbox:true,webSecurity:true}});win.contentView.addChildView(t.view);bind(t);resize()}t.url=url;t.loading=true;t.view.setVisible(true);t.view.webContents.loadURL(url).catch(()=>{});send('navigation:state',state(t));emit()});
ipcMain.handle('navigation:back',()=>{const w=active()?.view?.webContents;if(w?.canGoBack())w.goBack()});
ipcMain.handle('navigation:forward',()=>{const w=active()?.view?.webContents;if(w?.canGoForward())w.goForward()});
ipcMain.handle('navigation:reload',()=>{const w=active()?.view?.webContents;if(w?.isLoading())w.stop();else w?.reload()});
ipcMain.handle('external:open',(_e,url)=>shell.openExternal(normalize(url)));
