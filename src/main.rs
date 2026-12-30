#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    keyboard::{KeyCode, ModifiersState, PhysicalKey},
    window::{Window, WindowId},
};
use wry::{
    dpi::{LogicalPosition, LogicalSize as WebLogicalSize},
    PageLoadEvent, Rect, WebView, WebViewBuilder,
};
#[cfg(target_os = "windows")]
use wry::WebViewBuilderExtWindows;

const TOOLBAR_HEIGHT: f64 = 112.0;
const HOME_URL: &str = "https://ya.ru";
const MAX_TABS: usize = 3;

const TOOLBAR_HTML: &str = r#"<!doctype html>
<html lang="ru"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<style>
*{box-sizing:border-box}html,body{margin:0;width:100%;height:100%;overflow:hidden}
body{font:14px "Segoe UI",Arial,sans-serif;background:#f1f2f4;color:#202124}
.tabs{height:44px;display:flex;align-items:end;padding:0 12px;gap:5px;background:#e8eaf0;overflow:hidden}
.tab{height:35px;min-width:105px;max-width:220px;padding:0 8px 0 12px;display:flex;align-items:center;gap:8px;background:#f7f8fa;border-radius:10px 10px 0 0;color:#292b30;cursor:pointer;flex:0 1 190px}
.tab.active{background:#fff}.tabname{flex:1;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.favicon{width:9px;height:9px;border-radius:50%;background:#fc3f1d;flex:none}
.close{border:0;background:transparent;color:#818792;border-radius:50%;font-size:15px;width:22px;height:22px;cursor:pointer;flex:none}
.close:hover{background:#e8eaf0}.plus{height:30px;width:30px;border:0;border-radius:50%;background:transparent;font-size:22px;color:#555;cursor:pointer;flex:none}
.plus:hover,.nav:hover,.round:hover,.menu:hover{background:#e9edf2}
.toolbar{height:68px;display:flex;align-items:center;gap:7px;padding:0 14px;background:#fff;border-bottom:1px solid #e4e6eb}
.nav{width:34px;height:34px;border:0;border-radius:50%;background:transparent;color:#4b5563;font-size:20px;cursor:pointer;flex:none}
.address-wrap{height:40px;display:flex;align-items:center;flex:1;min-width:80px;border:1px solid #e2e5e9;border-radius:14px;background:#f4f5f7;padding:0 13px;gap:9px}
.address-wrap:focus-within{background:#fff;border-color:#aab8d2;box-shadow:0 0 0 2px #e6edfa}
input{border:0;outline:0;background:transparent;width:100%;font-size:14px;color:#24262a}
.round,.menu{width:35px;height:35px;border:0;border-radius:50%;background:transparent;color:#4b5563;font-size:18px;cursor:pointer;flex:none}
.panel{display:none;position:absolute;right:13px;top:51px;width:300px;max-height:calc(100% - 60px);overflow:auto;background:#fff;border:1px solid #e4e6eb;border-radius:15px;box-shadow:0 12px 35px #18243a25;padding:10px;z-index:5}
.panel.open{display:block}.panelhead{font-weight:600;padding:8px 9px 10px}.item{display:block;width:100%;border:0;text-align:left;background:#fff;border-radius:9px;padding:9px;color:#30343b;cursor:pointer;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.item:hover{background:#f1f3f6}.muted{color:#858b95;font-size:12px;padding:7px 9px}
#toast{display:none;position:absolute;left:16px;bottom:16px;max-width:min(520px,calc(100% - 32px));padding:11px 15px;border-radius:12px;background:#252a33;color:#fff;box-shadow:0 6px 24px #0003;z-index:10;font-size:13px}
#toast.show{display:block}
.sep{height:1px;background:#eceef1;margin:7px 0}
</style></head><body>
<div class="tabs" id="tabs"></div>
<div class="toolbar">
<button class="nav" title="Назад" onclick="send('back')">‹</button><button class="nav" title="Вперёд" onclick="send('forward')">›</button><button class="nav" title="Обновить" onclick="send('reload')">↻</button>
<div class="address-wrap"><span style="color:#7b8490">⌕</span><input id="address" spellcheck="false" autocomplete="off" placeholder="Введите адрес или поисковый запрос" onkeydown="if(event.key==='Enter')go()"></div>
<button class="round" title="Добавить закладку" onclick="send('bookmark')">☆</button><button class="round" title="Домой" onclick="send('home')">⌂</button><button class="menu" title="Меню" onclick="togglePanel()">⋮</button>
</div>
<div id="panel" class="panel"></div><div id="toast" role="status" aria-live="polite"></div>
<script>
function send(s){if(window.ipc)window.ipc.postMessage(s)}
function showToast(message){const t=document.getElementById('toast');t.textContent=message;t.classList.add('show');clearTimeout(window.toastTimer);window.toastTimer=setTimeout(()=>t.classList.remove('show'),3600)}
function go(){let v=document.getElementById('address').value.trim();if(v)send('navigate:'+encodeURIComponent(v))}
function renderTabs(items,active){
 const root=document.getElementById('tabs');root.innerHTML='';
 items.forEach((item,i)=>{
  const tab=document.createElement('div');tab.className='tab'+(i===active?' active':'');
  const dot=document.createElement('i');dot.className='favicon';
  const name=document.createElement('span');name.className='tabname';name.textContent=item.title||'Новая вкладка';
  const close=document.createElement('button');close.className='close';close.textContent='×';close.title='Закрыть вкладку';
  close.onclick=e=>{e.stopPropagation();send('close:'+i)};
  tab.append(dot,name,close);tab.onclick=()=>send('switch:'+i);root.appendChild(tab);
 });
 const plus=document.createElement('button');plus.className='plus';plus.title='Новая вкладка';plus.textContent='+';plus.onclick=()=>send('newtab');root.appendChild(plus);
}
function setAddress(value){document.getElementById('address').value=value||''}
function togglePanel(){document.getElementById('panel').classList.toggle('open');send('show:menu')}
function renderPanel(data){
 const p=document.getElementById('panel');p.innerHTML='';
 const head=document.createElement('div');head.className='panelhead';head.textContent='ЯRust — меню';p.appendChild(head);
 const actions=[['Новая вкладка','newtab'],['Добавить текущую страницу в закладки','bookmark'],['Закладки','show:bookmarks'],['История','show:history'],['Очистить историю','clearhistory'],['Настройки','show:settings']];
 actions.forEach(([label,cmd])=>{const b=document.createElement('button');b.className='item';b.textContent=label;b.onclick=()=>{send(cmd);p.classList.remove('open')};p.appendChild(b)});
 const sep=document.createElement('div');sep.className='sep';p.appendChild(sep);
 const title=document.createElement('div');title.className='panelhead';title.textContent=data.mode==='history'?'Недавняя история':data.mode==='bookmarks'?'Закладки':'Меню';p.appendChild(title);
 const list=data.mode==='history'?data.history:data.mode==='bookmarks'?data.bookmarks:[];
 if(list.length===0){const empty=document.createElement('div');empty.className='muted';empty.textContent='Здесь пока пусто';p.appendChild(empty)}
 list.forEach((item,index)=>{const row=document.createElement('div');row.style.display='flex';row.style.alignItems='center';const b=document.createElement('button');b.className='item';b.style.flex='1';b.textContent=item.title||item.url;b.title=item.url;b.onclick=()=>send('open:'+encodeURIComponent(item.url));row.appendChild(b);if(data.mode==='bookmarks'){const remove=document.createElement('button');remove.className='close';remove.title='Удалить закладку';remove.textContent='×';remove.onclick=()=>send('unbookmark:'+index);row.appendChild(remove)}p.appendChild(row)});
 if(data.mode==='settings'){const label=document.createElement('div');label.className='muted';label.textContent='Поисковая система';p.appendChild(label);[['Яндекс','yandex'],['Google','google'],['DuckDuckGo','duckduckgo']].forEach(([name,key])=>{const b=document.createElement('button');b.className='item';b.textContent=(data.search_engine===key?'✓  ':'')+name;b.onclick=()=>send('searchengine:'+key);p.appendChild(b)});const note=document.createElement('div');note.className='muted';note.textContent='Выбор сохраняется на этом компьютере.';p.appendChild(note)}
}
document.getElementById('address').addEventListener('focus',e=>e.target.select());
document.addEventListener('keydown',e=>{if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='l'){e.preventDefault();document.getElementById('address').focus()}if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='t'){e.preventDefault();send('newtab')}if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='w'){e.preventDefault();send('closeactive')}});
</script></body></html>"#;

#[derive(Clone, Serialize, Deserialize)]
struct Entry { title: String, url: String, visited: u64 }

#[derive(Default, Serialize, Deserialize)]
struct BrowserData {
    bookmarks: Vec<Entry>,
    history: Vec<Entry>,
    session_urls: Vec<String>,
    active_index: usize,
    #[serde(default = "default_search_engine")]
    search_engine: String,
}

fn default_search_engine() -> String { "yandex".into() }

enum BrowserEvent {
    Navigate(String), Open(String), Back, Forward, Reload, Home, NewTab,
    SwitchTab(usize), CloseTab(usize), CloseActive,
    PageLoaded(u64, String), TitleChanged(u64, String),
    Bookmark, RemoveBookmark(usize), ShowPanel(String), ClearHistory, SetSearchEngine(String), FocusAddress,
}

struct Tab { id: u64, view: WebView, title: String, url: String }

struct BrowserApp {
    window: Option<Window>,
    toolbar: Option<WebView>,
    tabs: Vec<Tab>,
    active: usize,
    next_tab_id: u64,
    proxy: EventLoopProxy<BrowserEvent>,
    data: BrowserData,
    modifiers: ModifiersState,
}

impl BrowserApp {
    fn new(proxy: EventLoopProxy<BrowserEvent>) -> Self {
        Self { window: None, toolbar: None, tabs: Vec::new(), active: 0, next_tab_id: 1, proxy, data: Self::load_data(), modifiers: ModifiersState::empty() }
    }

    fn data_path() -> PathBuf {
        let base = env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(env::temp_dir);
        base.join("YandexRustPrivacy").join("browser-data.json")
    }

    fn load_data() -> BrowserData {
        let mut data: BrowserData = fs::read(Self::data_path()).ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        if data.search_engine.is_empty() { data.search_engine = default_search_engine(); }
        data
    }

    fn save_data(&mut self) {
        self.data.session_urls = self.tabs.iter().map(|t| t.url.clone()).collect();
        self.data.active_index = self.active;
        let path = Self::data_path();
        if let Some(parent) = path.parent() { let _ = fs::create_dir_all(parent); }
        if let Ok(bytes) = serde_json::to_vec_pretty(&self.data) { let _ = fs::write(path, bytes); }
    }

    fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect { position: LogicalPosition::new(x, y).into(),
            size: WebLogicalSize::new(width.max(1.0), height.max(1.0)).into() }
    }

    fn dimensions(&self) -> (f64, f64) {
        let window = self.window.as_ref().unwrap();
        let size = window.inner_size(); let scale = window.scale_factor();
        (size.width as f64 / scale, size.height as f64 / scale)
    }

    fn layout_tabs(&self) {
        let (width, height) = self.dimensions();
        for (index, tab) in self.tabs.iter().enumerate() {
            let bounds = if index == self.active { Self::rect(0.0, TOOLBAR_HEIGHT, width, height-TOOLBAR_HEIGHT) }
                else { Self::rect(-10000.0, -10000.0, 1.0, 1.0) };
            let _ = tab.view.set_bounds(bounds);
        }
    }

    fn render_tabs(&self) {
        if let Some(toolbar)=&self.toolbar {
            let items:Vec<_>=self.tabs.iter().map(|t|serde_json::json!({"title":t.title})).collect();
            let json=serde_json::to_string(&items).unwrap_or_else(|_|"[]".into());
            let _=toolbar.evaluate_script(&format!("renderTabs({json},{});",self.active));
            if let Some(tab)=self.tabs.get(self.active) {
                let value=serde_json::to_string(&tab.url).unwrap_or_else(|_|"\"\"".into());
                let _=toolbar.evaluate_script(&format!("setAddress({value});"));
            }
        }
    }

    fn render_panel(&self, mode: &str) {
        if let Some(toolbar)=&self.toolbar {
            let mut data=serde_json::json!({"mode":mode,"bookmarks":[],"history":[],"search_engine":self.data.search_engine});
            if mode=="bookmarks" {
                data["bookmarks"]=serde_json::to_value(&self.data.bookmarks).unwrap_or_default();
            } else if mode=="history" {
                data["history"]=serde_json::to_value(self.data.history.iter().rev().take(30).collect::<Vec<_>>()).unwrap_or_default();
            }
            let json=serde_json::to_string(&data).unwrap_or_else(|_|"{}".into());
            let _=toolbar.evaluate_script(&format!("renderPanel({json});"));
        }
    }

    fn create_tab(&mut self, _event_loop: &ActiveEventLoop, url: &str) {
        if self.tabs.len()>=MAX_TABS {
            if let Some(toolbar)=&self.toolbar { let _=toolbar.evaluate_script("showToast('Достигнут лимит вкладок: 3. Закройте одну вкладку, чтобы открыть новую.');"); }
            return;
        }
        let Some(window)=self.window.as_ref() else{return};
        let (width,height)=self.dimensions();
        let index=self.next_tab_id; self.next_tab_id+=1;
        let proxy_load=self.proxy.clone();
        let proxy_title=self.proxy.clone();
        let mut builder=WebViewBuilder::new()
            .with_url(url)
            .with_bounds(Self::rect(0.0,TOOLBAR_HEIGHT,width,height-TOOLBAR_HEIGHT))
            .with_on_page_load_handler(move |event,url| {
                if matches!(event,PageLoadEvent::Finished) { let _=proxy_load.send_event(BrowserEvent::PageLoaded(index,url)); }
            })
            .with_document_title_changed_handler(move |title| { let _=proxy_title.send_event(BrowserEvent::TitleChanged(index,title)); });
        // Keep a shared profile for tabs. Extension hosting is temporarily disabled:
        // the current UI has no extension manager yet, and older WebView2 runtimes
        // may fail when extension support is initialized.
        #[cfg(target_os = "windows")]
        {
            builder = builder.with_profile_name("Default");
        }
        match builder.build_as_child(window) {
            Ok(view)=>{
                self.tabs.push(Tab{id:index,view,title:"Загрузка…".into(),url:url.into()});
                self.active=self.tabs.len()-1; self.layout_tabs(); self.render_tabs(); self.save_data();
            }
            Err(error)=>{
                eprintln!("Не удалось создать вкладку WebView2: {error}");
                let message=serde_json::to_string(&format!("Не удалось открыть вкладку: {error}"))
                    .unwrap_or_else(|_|"\"Не удалось открыть вкладку\"".into());
                if let Some(toolbar)=&self.toolbar { let _=toolbar.evaluate_script(&format!("showToast({message});")); }
            }
        }
    }

    fn navigate(&self,value:&str) {
        let Some(url)=resolve_navigation_target(value,&self.data.search_engine) else{return};
        if let Some(tab)=self.tabs.get(self.active){let _=tab.view.load_url(&url);}
    }

    fn add_history(&mut self,index:usize,url:String) {
        if url.is_empty() || url.starts_with("about:") {return}
        let title=self.tabs.get(index).map(|t|t.title.clone()).unwrap_or_else(||url.clone());
        let visited=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        if self.data.history.last().map(|e|e.url.as_str())!=Some(url.as_str()) {
            self.data.history.push(Entry{title,url:url.clone(),visited});
            if self.data.history.len()>500 { self.data.history.drain(0..self.data.history.len()-500); }
        }
        if let Some(tab)=self.tabs.get_mut(index){tab.url=url;}
        self.save_data();
    }

    fn bookmark_current(&mut self) {
        if let Some(tab)=self.tabs.get(self.active) {
            let url=tab.url.clone(); let title=tab.title.clone();
            if !url.is_empty() && !url.starts_with("about:") && !self.data.bookmarks.iter().any(|e|e.url==url) {
                let visited=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
                self.data.bookmarks.push(Entry{title,url,visited});
            }
            self.save_data(); self.render_panel("bookmarks");
        }
    }

    fn close_tab(&mut self,index:usize) {
        if index>=self.tabs.len(){return}
        if self.tabs.len()==1 {
            if let Some(tab)=self.tabs.first(){let _=tab.view.load_url(HOME_URL);}
            return
        }
        self.tabs.remove(index);
        if self.active>index{self.active-=1}else if self.active>=self.tabs.len(){self.active=self.tabs.len()-1}
        self.layout_tabs();self.render_tabs();self.save_data();
    }

    fn handle(&mut self,event_loop:&ActiveEventLoop,event:BrowserEvent) {
        match event {
            BrowserEvent::Navigate(v)|BrowserEvent::Open(v)=>self.navigate(&v),
            BrowserEvent::Back=>if let Some(t)=self.tabs.get(self.active){let _=t.view.go_back();},
            BrowserEvent::Forward=>if let Some(t)=self.tabs.get(self.active){let _=t.view.go_forward();},
            BrowserEvent::Reload=>if let Some(t)=self.tabs.get(self.active){let _=t.view.reload();},
            BrowserEvent::Home=>if let Some(t)=self.tabs.get(self.active){let _=t.view.load_url(HOME_URL);},
            BrowserEvent::NewTab=>self.create_tab(event_loop,HOME_URL),
            BrowserEvent::SwitchTab(i)=>if i<self.tabs.len(){self.active=i;self.layout_tabs();self.render_tabs();self.save_data();},
            BrowserEvent::CloseTab(i)=>self.close_tab(i),
            BrowserEvent::CloseActive=>self.close_tab(self.active),
            BrowserEvent::PageLoaded(id,url)=>{if let Some(i)=self.tabs.iter().position(|t|t.id==id){self.add_history(i,url);self.render_tabs();}},
            BrowserEvent::TitleChanged(id,title)=>{if let Some(i)=self.tabs.iter().position(|t|t.id==id){let url=if let Some(t)=self.tabs.get_mut(i){t.title=title.clone();t.url.clone()}else{String::new()};if let Some(entry)=self.data.history.iter_mut().rev().find(|e|e.url==url){entry.title=title;}self.save_data();self.render_tabs();}},
            BrowserEvent::Bookmark=>self.bookmark_current(),
            BrowserEvent::RemoveBookmark(i)=>{if i<self.data.bookmarks.len(){self.data.bookmarks.remove(i);self.save_data();self.render_panel("bookmarks");}},
            BrowserEvent::ShowPanel(mode)=>self.render_panel(&mode),
            BrowserEvent::SetSearchEngine(engine)=>{if ["yandex","google","duckduckgo"].contains(&engine.as_str()){self.data.search_engine=engine;self.save_data();self.render_panel("settings");}},
            BrowserEvent::ClearHistory=>{self.data.history.clear();self.save_data();self.render_panel("history");},
            BrowserEvent::FocusAddress=>{if let Some(toolbar)=&self.toolbar{let _=toolbar.evaluate_script("document.getElementById(\"address\").focus();");}},
        }
    }
}

fn ipc_event(message:&str)->Option<BrowserEvent>{
    if let Some(v)=message.strip_prefix("navigate:"){return Some(BrowserEvent::Navigate(percent_decode(v)))}
    if let Some(v)=message.strip_prefix("open:"){return Some(BrowserEvent::Open(percent_decode(v)))}
    if let Some(v)=message.strip_prefix("switch:"){return v.parse().ok().map(BrowserEvent::SwitchTab)}
    if let Some(v)=message.strip_prefix("close:"){return v.parse().ok().map(BrowserEvent::CloseTab)}
    if let Some(v)=message.strip_prefix("unbookmark:"){return v.parse().ok().map(BrowserEvent::RemoveBookmark)}
    if let Some(v)=message.strip_prefix("show:"){return Some(BrowserEvent::ShowPanel(v.into()))}
    if let Some(v)=message.strip_prefix("searchengine:"){return Some(BrowserEvent::SetSearchEngine(v.into()))}
    Some(match message {
        "back"=>BrowserEvent::Back,"forward"=>BrowserEvent::Forward,"reload"=>BrowserEvent::Reload,
        "home"=>BrowserEvent::Home,"newtab"=>BrowserEvent::NewTab,"closeactive"=>BrowserEvent::CloseActive,
        "bookmark"=>BrowserEvent::Bookmark,"clearhistory"=>BrowserEvent::ClearHistory,"focusaddress"=>BrowserEvent::FocusAddress,
        "panel"=>return None,_=>return None,
    })
}

impl ApplicationHandler<BrowserEvent> for BrowserApp {
    fn resumed(&mut self,event_loop:&ActiveEventLoop){
        if self.window.is_some(){return}
        let attrs=Window::default_attributes().with_title("ЯRust — браузер")
            .with_inner_size(LogicalSize::new(1180.0,760.0))
            .with_min_inner_size(LogicalSize::new(720.0,480.0));
        let window=match event_loop.create_window(attrs){Ok(w)=>w,Err(e)=>{eprintln!("Ошибка создания окна: {e}");event_loop.exit();return}};
        self.window=Some(window);
        let(width,_)=self.dimensions();
        let proxy=self.proxy.clone();
        let toolbar=match WebViewBuilder::new().with_html(TOOLBAR_HTML)
            .with_bounds(Self::rect(0.0,0.0,width,TOOLBAR_HEIGHT))
            .with_ipc_handler(move|request|{
                if let Some(event)=ipc_event(request.body()){let _=proxy.send_event(event);}
            }).build_as_child(self.window.as_ref().unwrap()){
                Ok(v)=>v,Err(e)=>{eprintln!("Не удалось создать панель браузера: {e}");event_loop.exit();return}
            };
        self.toolbar=Some(toolbar);
        // Start with only the previously active page. Creating several WebView2
        // instances at once can exhaust memory on low-RAM Windows PCs.
        let restore_url=self.data.session_urls
            .get(self.data.active_index.min(self.data.session_urls.len().saturating_sub(1)))
            .cloned()
            .filter(|url| !url.is_empty())
            .unwrap_or_else(|| HOME_URL.to_string());
        self.create_tab(event_loop,&restore_url);
        self.active=0;
        self.layout_tabs();self.render_tabs();self.save_data();
    }

    fn user_event(&mut self,event_loop:&ActiveEventLoop,event:BrowserEvent){self.handle(event_loop,event);}

    fn window_event(&mut self,event_loop:&ActiveEventLoop,_id:WindowId,event:WindowEvent){
        match event {
            WindowEvent::CloseRequested=>{self.save_data();event_loop.exit();}
            WindowEvent::ModifiersChanged(modifiers)=>{self.modifiers=modifiers.state();}
            WindowEvent::KeyboardInput{event,..} if event.state==ElementState::Pressed && self.modifiers.contains(ModifiersState::CONTROL)=>{
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::KeyL)=>{if let Some(toolbar)=&self.toolbar{let _=toolbar.evaluate_script("document.getElementById(\"address\").focus();");}}
                    PhysicalKey::Code(KeyCode::KeyT)=>{let _=self.proxy.send_event(BrowserEvent::NewTab);}
                    PhysicalKey::Code(KeyCode::KeyW)=>{let _=self.proxy.send_event(BrowserEvent::CloseActive);}
                    _=>{}
                }
            }
            WindowEvent::Resized(size)=>{
                if let Some(window)=&self.window{
                    let scale=window.scale_factor();let width=size.width as f64/scale;
                    if let Some(toolbar)=&self.toolbar{let _=toolbar.set_bounds(Self::rect(0.0,0.0,width,TOOLBAR_HEIGHT));}
                    self.layout_tabs();
                }
            }
            _=>{}
        }
    }
}

fn percent_encode(input:&str)->String{
    let mut out=String::new();
    for byte in input.bytes(){if byte.is_ascii_alphanumeric()||b"-_.~".contains(&byte){out.push(byte as char)}else{out.push_str(&format!("%{byte:02X}"))}}
    out
}
fn percent_decode(input:&str)->String{
    let bytes=input.as_bytes();let mut out=Vec::with_capacity(bytes.len());let mut i=0;
    while i<bytes.len(){if bytes[i]==b'%'&&i+2<bytes.len(){if let Ok(v)=u8::from_str_radix(&input[i+1..i+3],16){out.push(v);i+=3;continue}}out.push(bytes[i]);i+=1;}
    String::from_utf8_lossy(&out).into_owned()
}

fn resolve_navigation_target(value:&str,search_engine:&str)->Option<String>{
    let input=value.trim();
    if input.is_empty(){return None}

    if input.starts_with("//"){return Some(format!("https:{input}"))}
    if input.get(..7).map(|s|s.eq_ignore_ascii_case("http://")).unwrap_or(false)
        || input.get(..8).map(|s|s.eq_ignore_ascii_case("https://")).unwrap_or(false) {
        return Some(input.to_string());
    }

    let first=input.split(|ch| ch=='/' || ch=='?' || ch=='#').next().unwrap_or("");
    let has_whitespace=input.chars().any(char::is_whitespace);
    let is_local_host=first.eq_ignore_ascii_case("localhost")
        || first.to_ascii_lowercase().starts_with("localhost:");
    let is_ipv6=first.starts_with('[') && first.contains(']');
    let has_domain_dot=first.contains('.');
    let looks_like_host=!has_whitespace && (is_local_host || is_ipv6 || has_domain_dot);
    if looks_like_host {
        let scheme=if is_local_host {"http://"} else {"https://"};
        return Some(format!("{scheme}{input}"));
    }

    let base=match search_engine {
        "google"=>"https://www.google.com/search?q=",
        "duckduckgo"=>"https://duckduckgo.com/?q=",
        _=>"https://yandex.ru/search/?text=",
    };
    Some(format!("{base}{}",percent_encode(input)))
}

#[cfg(test)]
mod navigation_tests {
    use super::resolve_navigation_target;

    #[test]
    fn empty_input_is_ignored(){assert_eq!(resolve_navigation_target("  ","yandex"),None);}
    #[test]
    fn domain_gets_https(){assert_eq!(resolve_navigation_target("ya.ru","yandex").as_deref(),Some("https://ya.ru"));}
    #[test]
    fn localhost_with_port_is_a_url(){assert_eq!(resolve_navigation_target("localhost:3000","yandex").as_deref(),Some("http://localhost:3000"));}
    #[test]
    fn protocol_is_case_insensitive(){assert_eq!(resolve_navigation_target("HTTPS://ya.ru","yandex").as_deref(),Some("HTTPS://ya.ru"));}
    #[test]
    fn protocol_relative_url_is_supported(){assert_eq!(resolve_navigation_target("//ya.ru","yandex").as_deref(),Some("https://ya.ru"));}
    #[test]
    fn plain_text_uses_yandex_search(){assert_eq!(resolve_navigation_target("погода в Пышме","yandex").as_deref(),Some("https://yandex.ru/search/?text=%D0%BF%D0%BE%D0%B3%D0%BE%D0%B4%D0%B0%20%D0%B2%20%D0%9F%D1%8B%D1%88%D0%BC%D0%B5"));}
    #[test]
    fn alternate_search_engine_is_respected(){assert_eq!(resolve_navigation_target("rust browser","google").as_deref(),Some("https://www.google.com/search?q=rust%20browser"));}
}

fn main(){
    let event_loop=EventLoop::<BrowserEvent>::with_user_event().build().expect("Не удалось создать цикл событий Windows");
    let proxy=event_loop.create_proxy();let mut app=BrowserApp::new(proxy);
    if let Err(error)=event_loop.run_app(&mut app){eprintln!("Ошибка приложения: {error}");}
}
