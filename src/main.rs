#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::Write,
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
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

const HOME_URL: &str = "yarust://newtab";
const NEW_TAB_HTML: &str = include_str!("../assets/newtab.html");
const MAX_TABS: usize = 8;

// Rust owns browser state and navigation. A small JS layer paints the toolbar
// inside the active WebView, avoiding a second WebView just for browser chrome.
const BROWSER_CHROME_SCRIPT: &str = r#"(() => {
  if (window.top !== window || window.__yarustChromeInstalled) return;
  window.__yarustChromeInstalled = true;

  const install = () => {
    if (!document.documentElement || !document.body) {
      requestAnimationFrame(install);
      return;
    }
    const host = document.createElement("div");
    host.id = "yarust-browser-chrome";
    Object.assign(host.style, {
      position: "fixed", left: "0", top: "0", right: "0", height: "84px",
      zIndex: "2147483647", display: "block", contain: "layout style",
      fontFamily: '"Segoe UI", Arial, sans-serif'
    });
    const root = host.attachShadow({ mode: "open" });
    root.innerHTML =
      '<style>' +
      '*{box-sizing:border-box}' +
      '.frame{height:84px;background:#70787d;color:#eef2f4;box-shadow:0 1px 3px #0002}' +
      '.tabs{height:36px;display:flex;align-items:end;gap:5px;padding:0 12px;overflow:hidden}' +
      '.tab{height:31px;min-width:80px;max-width:220px;flex:0 1 190px;display:flex;align-items:center;gap:7px;padding:0 7px 0 11px;background:#858d92;color:#fff;border-radius:10px 10px 0 0;cursor:pointer}' +
      '.tab.active{background:#f4f5f6;color:#24292d}' +
      '.name{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:12px}' +
      '.dot{width:9px;height:9px;border-radius:50%;background:#fc3f1d;flex:none}' +
      'button{font:inherit;border:0;cursor:pointer}' +
      '.close{background:transparent;color:#818792;border-radius:50%;width:21px;height:21px;font-size:15px}' +
      '.plus{height:29px;width:29px;border-radius:50%;background:transparent;color:#f5f7f8;font-size:22px;flex:none}' +
      '.toolbar{height:48px;display:flex;align-items:center;gap:7px;padding:0 12px;border-top:1px solid #ffffff20}' +
      '.nav,.round,.menu{height:32px;min-width:30px;border-radius:50%;background:transparent;color:#f4f6f7;font-size:19px}' +
      '.nav:hover,.round:hover,.menu:hover,.plus:hover{background:#ffffff24}' +
      '.address{height:34px;display:flex;align-items:center;gap:8px;flex:1;min-width:90px;padding:0 13px;border:1px solid #ffffff12;border-radius:19px;background:#858d92}' +
      '.address:focus-within{background:#929ba1;border-color:#c5d0d5}' +
      'input{width:100%;min-width:0;border:0;outline:0;background:transparent;color:white;font:14px "Segoe UI",Arial,sans-serif}' +
      'input::placeholder{color:#e0e5e8}' +
      '.panel{display:none;position:absolute;right:12px;top:51px;width:290px;max-height:calc(100vh - 100px);overflow:auto;background:#fff;color:#30343b;border:1px solid #e4e6eb;border-radius:14px;box-shadow:0 12px 35px #18243a40;padding:9px}' +
      '.panel.open{display:block}' +
      '.head{font-size:13px;font-weight:650;padding:8px 9px}' +
      '.item{display:block;width:100%;text-align:left;background:#fff;color:#30343b;border-radius:8px;padding:9px;font-size:13px}' +
      '.item:hover{background:#f1f3f6}' +
      '.muted{color:#858b95;font-size:12px;padding:7px 9px}' +
      '.sep{height:1px;background:#eceef1;margin:7px 0}' +
      '</style>' +
      '<div class="frame"><div class="tabs" id="tabs"></div>' +
      '<div class="toolbar">' +
      '<button class="nav" data-action="back" title="Назад">‹</button>' +
      '<button class="nav" data-action="forward" title="Вперёд">›</button>' +
      '<button class="nav" data-action="reload" title="Обновить">↻</button>' +
      '<div class="address"><span style="color:#e2e8eb">⌕</span><input id="address" spellcheck="false" autocomplete="off" placeholder="Введите запрос или адрес"></div>' +
      '<button class="round" data-action="bookmark" title="Добавить закладку">☆</button>' +
      '<button class="round" data-action="home" title="Домой">⌂</button>' +
      '<button class="menu" id="menu" title="Меню">⋮</button></div>' +
      '<div class="panel" id="panel"></div></div>';

    const $ = id => root.getElementById(id);
    const send = value => {
      if (window.ipc && typeof window.ipc.postMessage === "function") window.ipc.postMessage(value);
    };

    root.querySelectorAll("[data-action]").forEach(button =>
      button.addEventListener("click", () => send(button.dataset.action))
    );
    $("menu").addEventListener("click", () => {
      $("panel").classList.toggle("open");
      send("show:menu");
    });
    $("address").addEventListener("keydown", event => {
      if (event.key === "Enter") {
        const value = $("address").value.trim();
        if (value) send("navigate:" + encodeURIComponent(value));
      }
    });
    $("address").addEventListener("focus", event => event.target.select());

    root.addEventListener("click", event => {
      const path = event.composedPath();
      const close = path.find(node => node && node.dataset && node.dataset.closeIndex !== undefined);
      if (close) {
        event.stopPropagation();
        send("close:" + close.dataset.closeIndex);
        return;
      }
      const tab = path.find(node => node && node.dataset && node.dataset.tabIndex !== undefined);
      if (tab) { send("switch:" + tab.dataset.tabIndex); return; }
      const action = path.find(node => node && node.dataset && node.dataset.panelAction);
      if (action) {
        send(action.dataset.panelAction);
        $("panel").classList.remove("open");
        return;
      }
      const open = path.find(node => node && node.dataset && node.dataset.openUrl);
      if (open) { send("open:" + encodeURIComponent(open.dataset.openUrl)); return; }
      const remove = path.find(node => node && node.dataset && node.dataset.removeBookmark !== undefined);
      if (remove) send("unbookmark:" + remove.dataset.removeBookmark);
    });

    window.__yarustRenderTabs = (items, active) => {
      const target = $("tabs");
      target.replaceChildren();
      items.forEach((item, index) => {
        const tab = document.createElement("div");
        tab.className = "tab" + (index === active ? " active" : "");
        tab.dataset.tabIndex = index;
        const dot = document.createElement("i");
        dot.className = "dot";
        const name = document.createElement("span");
        name.className = "name";
        name.textContent = item.title || "Новая вкладка";
        const close = document.createElement("button");
        close.className = "close";
        close.textContent = "×";
        close.title = "Закрыть вкладку";
        close.dataset.closeIndex = index;
        tab.append(dot, name, close);
        target.append(tab);
      });
      const add = document.createElement("button");
      add.className = "plus";
      add.textContent = "+";
      add.title = "Новая вкладка";
      add.addEventListener("click", () => send("newtab"));
      target.append(add);
    };

    window.__yarustSetAddress = value => { $("address").value = value || ""; };
    window.__yarustFocusAddress = () => {
      $("address").focus();
      $("address").select();
    };
    window.__yarustRenderPanel = data => {
      const panel = $("panel");
      panel.replaceChildren();
      const head = document.createElement("div");
      head.className = "head";
      head.textContent = "ЯRust — меню";
      panel.append(head);
      const actions = [
        ["Новая вкладка", "newtab"],
        ["Добавить страницу в закладки", "bookmark"],
        ["Закладки", "show:bookmarks"],
        ["История", "show:history"],
        ["Очистить историю", "clearhistory"],
        ["Настройки", "show:settings"]
      ];
      actions.forEach(([label, action]) => {
        const button = document.createElement("button");
        button.className = "item";
        button.textContent = label;
        button.dataset.panelAction = action;
        panel.append(button);
      });
      const line = document.createElement("div");
      line.className = "sep";
      panel.append(line);
      const title = document.createElement("div");
      title.className = "head";
      title.textContent = data.mode === "history" ? "Недавняя история" :
        data.mode === "bookmarks" ? "Закладки" : "Меню";
      panel.append(title);
      const list = data.mode === "history" ? data.history :
        data.mode === "bookmarks" ? data.bookmarks : [];
      if (!list || !list.length) {
        const empty = document.createElement("div");
        empty.className = "muted";
        empty.textContent = "Здесь пока пусто";
        panel.append(empty);
      }
      (list || []).forEach((item, index) => {
        const row = document.createElement("div");
        row.style.display = "flex";
        row.style.alignItems = "center";
        const button = document.createElement("button");
        button.className = "item";
        button.style.flex = "1";
        button.textContent = item.title || item.url;
        button.title = item.url;
        button.dataset.openUrl = item.url;
        row.append(button);
        if (data.mode === "bookmarks") {
          const remove = document.createElement("button");
          remove.className = "close";
          remove.title = "Удалить закладку";
          remove.textContent = "×";
          remove.dataset.removeBookmark = index;
          row.append(remove);
        }
        panel.append(row);
      });
      if (data.mode === "settings") {
        const label = document.createElement("div");
        label.className = "muted";
        label.textContent = "Поисковая система";
        panel.append(label);
        [["Яндекс","yandex"],["Google","google"],["DuckDuckGo","duckduckgo"]].forEach(([name,key]) => {
          const button = document.createElement("button");
          button.className = "item";
          button.textContent = (data.search_engine === key ? "✓  " : "") + name;
          button.dataset.panelAction = "searchengine:" + key;
          panel.append(button);
        });
      }
    };

    document.documentElement.style.setProperty("scroll-padding-top", "84px");
    document.body.style.setProperty("padding-top", "84px", "important");
    document.documentElement.append(host);
    document.addEventListener("keydown", event => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "l") {
        event.preventDefault();
        window.__yarustFocusAddress();
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "t") {
        event.preventDefault();
        send("newtab");
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "w") {
        event.preventDefault();
        send("closeactive");
      }
    }, true);
  };

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", install, { once: true });
  } else {
    install();
  }
})();"#;

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    title: String,
    url: String,
    visited: u64,
}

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
    Bookmark, RemoveBookmark(usize), ShowPanel(String), ClearHistory, SetSearchEngine(String),
}

struct Tab {
    id: u64,
    title: String,
    url: String,
    navigation: Vec<String>,
    navigation_index: usize,
}

impl Tab {
    fn new(id: u64, url: String) -> Self {
        Self {
            id,
            title: if url == HOME_URL { "Новая вкладка".into() } else { "Загрузка…".into() },
            navigation: vec![url.clone()],
            navigation_index: 0,
            url,
        }
    }

    fn set_navigation(&mut self, url: String) {
        if self.navigation.get(self.navigation_index) == Some(&url) {
            self.url = url;
            return;
        }
        self.navigation.truncate(self.navigation_index + 1);
        self.navigation.push(url.clone());
        self.navigation_index = self.navigation.len() - 1;
        if self.navigation.len() > 100 {
            self.navigation.remove(0);
            self.navigation_index = self.navigation.len() - 1;
        }
        self.url = url;
    }

    fn update_loaded_url(&mut self, url: String) {
        if let Some(current) = self.navigation.get_mut(self.navigation_index) {
            *current = url.clone();
        }
        self.url = url;
    }
}

struct BrowserApp {
    window: Option<Window>,
    view: Option<WebView>,
    tabs: Vec<Tab>,
    active: usize,
    next_tab_id: u64,
    proxy: EventLoopProxy<BrowserEvent>,
    active_tab_id: Arc<AtomicU64>,
    data: BrowserData,
    modifiers: ModifiersState,
}

impl BrowserApp {
    fn new(proxy: EventLoopProxy<BrowserEvent>) -> Self {
        Self {
            window: None, view: None, tabs: Vec::new(), active: 0, next_tab_id: 1,
            proxy, active_tab_id: Arc::new(AtomicU64::new(0)),
            data: Self::load_data(), modifiers: ModifiersState::empty(),
        }
    }

    fn data_path() -> PathBuf {
        let base = env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(env::temp_dir);
        base.join("YandexRustPrivacy").join("browser-data.json")
    }

    fn load_data() -> BrowserData {
        let mut data: BrowserData = fs::read(Self::data_path()).ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
        if data.search_engine.is_empty() { data.search_engine = default_search_engine(); }
        data
    }

    fn save_data(&mut self) {
        self.data.session_urls = self.tabs.iter().map(|tab| tab.url.clone()).collect();
        self.data.active_index = self.active;
        let path = Self::data_path();
        if let Some(parent) = path.parent() {
            if let Err(error) = fs::create_dir_all(parent) {
                log_diagnostic(&format!("Не удалось создать каталог профиля: {error}"));
                return;
            }
        }
        let bytes = match serde_json::to_vec_pretty(&self.data) {
            Ok(bytes) => bytes,
            Err(error) => {
                log_diagnostic(&format!("Не удалось сериализовать профиль: {error}"));
                return;
            }
        };
        let mut temporary = path.clone();
        temporary.set_extension("json.tmp");
        if let Err(error) = fs::write(&temporary, bytes) {
            log_diagnostic(&format!("Не удалось записать временный профиль: {error}"));
            return;
        }
        if let Err(error) = fs::rename(&temporary, &path) {
            // Windows does not replace an existing destination with rename().
            let _ = fs::remove_file(&path);
            if let Err(second_error) = fs::rename(&temporary, &path) {
                log_diagnostic(&format!("Не удалось сохранить профиль: {error}; повтор: {second_error}"));
                let _ = fs::remove_file(&temporary);
            }
        }
    }

    fn rect(width: f64, height: f64) -> Rect {
        Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: WebLogicalSize::new(width.max(1.0), height.max(1.0)).into(),
        }
    }

    fn dimensions(&self) -> (f64, f64) {
        let window = self.window.as_ref().unwrap();
        let size = window.inner_size();
        let scale = window.scale_factor();
        (size.width as f64 / scale, size.height as f64 / scale)
    }

    fn load_active_page(&self) {
        let Some(view) = self.view.as_ref() else { return };
        let Some(tab) = self.tabs.get(self.active) else { return };
        let result = if tab.url == HOME_URL {
            view.load_html(NEW_TAB_HTML)
        } else {
            view.load_url(&tab.url)
        };
        if let Err(error) = result {
            log_diagnostic(&format!("Ошибка перехода на {}: {error}", tab.url));
            if let Some(window) = self.window.as_ref() {
                window.set_title("ЯRust — ошибка загрузки страницы");
            }
        }
    }

    fn render_tabs(&self) {
        let Some(view) = self.view.as_ref() else { return };
        let items: Vec<_> = self.tabs.iter().map(|tab| serde_json::json!({"title":tab.title})).collect();
        let json = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
        let address = self.tabs.get(self.active).filter(|tab| tab.url != HOME_URL)
            .map(|tab| tab.url.as_str()).unwrap_or("");
        let address_json = serde_json::to_string(address).unwrap_or_else(|_| "\"\"".into());
        let script = format!(
            "if(window.__yarustRenderTabs)window.__yarustRenderTabs({json},{});if(window.__yarustSetAddress)window.__yarustSetAddress({address_json});",
            self.active
        );
        let _ = view.evaluate_script(&script);
    }

    fn render_panel(&self, mode: &str) {
        let Some(view) = self.view.as_ref() else { return };
        let mut data = serde_json::json!({
            "mode":mode,"bookmarks":[],"history":[],"search_engine":self.data.search_engine
        });
        if mode == "bookmarks" {
            data["bookmarks"] = serde_json::to_value(&self.data.bookmarks).unwrap_or_default();
        } else if mode == "history" {
            data["history"] = serde_json::to_value(
                self.data.history.iter().rev().take(30).collect::<Vec<_>>()
            ).unwrap_or_default();
        }
        let json = serde_json::to_string(&data).unwrap_or_else(|_| "{}".into());
        let _ = view.evaluate_script(&format!(
            "if(window.__yarustRenderPanel)window.__yarustRenderPanel({json});"
        ));
    }

    fn create_webview(&mut self, event_loop: &ActiveEventLoop, initial_url: &str) {
        let Some(window) = self.window.as_ref() else { return };
        let (width, height) = self.dimensions();
        let active_id = self.active_tab_id.clone();
        let proxy_load = self.proxy.clone();
        let proxy_title = self.proxy.clone();
        let title_tab_id = self.active_tab_id.clone();

        let mut builder = if initial_url == HOME_URL {
            WebViewBuilder::new().with_html(NEW_TAB_HTML)
        } else {
            WebViewBuilder::new().with_url(initial_url)
        };
        builder = builder
            .with_bounds(Self::rect(width, height))
            .with_initialization_script(BROWSER_CHROME_SCRIPT)
            .with_on_page_load_handler(move |event, url| {
                if matches!(event, PageLoadEvent::Finished) {
                    let id = active_id.load(Ordering::Relaxed);
                    let _ = proxy_load.send_event(BrowserEvent::PageLoaded(id, url));
                }
            })
            .with_document_title_changed_handler(move |title| {
                let id = title_tab_id.load(Ordering::Relaxed);
                let _ = proxy_title.send_event(BrowserEvent::TitleChanged(id, title));
            });

        let proxy_ipc = self.proxy.clone();
        builder = builder.with_ipc_handler(move |request| {
            if let Some(event) = ipc_event(request.body()) {
                let _ = proxy_ipc.send_event(event);
            }
        });

        #[cfg(target_os = "windows")]
        { builder = builder.with_profile_name("YandexRustPrivacy"); }

        match builder.build_as_child(window) {
            Ok(view) => {
                self.view = Some(view);
                log_diagnostic("WebView2 успешно создан");
            }
            Err(error) => {
                log_diagnostic(&format!("Не удалось создать WebView2: {error}"));
                window.set_title("ЯRust — не удалось запустить WebView2 (подробности в журнале)");
                // Keep the native window open so the user can read the diagnostic
                // log instead of silently terminating the whole application.
                let _ = event_loop;
            }
        }
    }

    fn navigate_to(&mut self, url: String, add_to_stack: bool) {
        if url.trim().is_empty() { return; }
        if let Some(tab) = self.tabs.get_mut(self.active) {
            if add_to_stack { tab.set_navigation(url.clone()); }
            else { tab.url = url.clone(); }
            tab.title = if url == HOME_URL { "Новая вкладка".into() } else { "Загрузка…".into() };
        }
        self.active_tab_id.store(
            self.tabs.get(self.active).map(|tab| tab.id).unwrap_or(0), Ordering::Relaxed
        );
        self.load_active_page();
        self.render_tabs();
        self.save_data();
    }

    fn navigate(&mut self, value: &str) {
        let input = value.trim();
        if input.is_empty() { return; }
        let url = if input == HOME_URL { HOME_URL.to_string() }
        else if input.starts_with("https://") || input.starts_with("http://") { input.to_string() }
        else if input.contains('.') && !input.contains(' ') { format!("https://{input}") }
        else {
            let base = match self.data.search_engine.as_str() {
                "google" => "https://www.google.com/search?q=",
                "duckduckgo" => "https://duckduckgo.com/?q=",
                _ => "https://yandex.ru/search/?text=",
            };
            format!("{base}{}", percent_encode(input))
        };
        self.navigate_to(url, true);
    }

    fn add_history(&mut self, index: usize, url: String) {
        if url.is_empty() || url.starts_with("about:") { return; }
        let title = self.tabs.get(index).map(|tab| tab.title.clone()).unwrap_or_else(|| url.clone());
        let visited = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        if self.data.history.last().map(|entry| entry.url.as_str()) != Some(url.as_str()) {
            self.data.history.push(Entry { title, url: url.clone(), visited });
            if self.data.history.len() > 500 {
                let excess = self.data.history.len() - 500;
                self.data.history.drain(0..excess);
            }
        }
        if let Some(tab) = self.tabs.get_mut(index) { tab.update_loaded_url(url); }
        self.save_data();
    }

    fn bookmark_current(&mut self) {
        if let Some(tab) = self.tabs.get(self.active) {
            let url = tab.url.clone();
            let title = tab.title.clone();
            if !url.is_empty() && url != HOME_URL && !url.starts_with("about:")
                && !self.data.bookmarks.iter().any(|entry| entry.url == url)
            {
                let visited = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
                self.data.bookmarks.push(Entry { title, url, visited });
            }
            self.save_data();
            self.render_panel("bookmarks");
        }
    }

    fn create_tab(&mut self, event_loop: &ActiveEventLoop, url: &str) {
        if self.tabs.len() >= MAX_TABS { self.render_panel("settings"); return; }
        let id = self.next_tab_id;
        self.next_tab_id += 1;
        self.tabs.push(Tab::new(id, url.to_string()));
        self.active = self.tabs.len() - 1;
        self.active_tab_id.store(id, Ordering::Relaxed);
        if self.view.is_none() { self.create_webview(event_loop, url); }
        else { self.load_active_page(); }
        self.render_tabs();
        self.save_data();
    }

    fn close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() { return; }
        if self.tabs.len() == 1 {
            self.navigate_to(HOME_URL.to_string(), true);
            return;
        }
        self.tabs.remove(index);
        if self.active > index { self.active -= 1; }
        else if self.active >= self.tabs.len() { self.active = self.tabs.len() - 1; }
        let id = self.tabs[self.active].id;
        self.active_tab_id.store(id, Ordering::Relaxed);
        self.load_active_page();
        self.render_tabs();
        self.save_data();
    }

    fn go_back(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active) else { return };
        if tab.navigation_index == 0 { return; }
        tab.navigation_index -= 1;
        tab.url = tab.navigation[tab.navigation_index].clone();
        tab.title = "Загрузка…".into();
        self.load_active_page();
        self.render_tabs();
        self.save_data();
    }

    fn go_forward(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active) else { return };
        if tab.navigation_index + 1 >= tab.navigation.len() { return; }
        tab.navigation_index += 1;
        tab.url = tab.navigation[tab.navigation_index].clone();
        tab.title = "Загрузка…".into();
        self.load_active_page();
        self.render_tabs();
        self.save_data();
    }

    fn handle(&mut self, event_loop: &ActiveEventLoop, event: BrowserEvent) {
        match event {
            BrowserEvent::Navigate(value) | BrowserEvent::Open(value) => self.navigate(&value),
            BrowserEvent::Back => self.go_back(),
            BrowserEvent::Forward => self.go_forward(),
            BrowserEvent::Reload => if let Some(view) = self.view.as_ref() { let _ = view.reload(); },
            BrowserEvent::Home => self.navigate_to(HOME_URL.to_string(), true),
            BrowserEvent::NewTab => self.create_tab(event_loop, HOME_URL),
            BrowserEvent::SwitchTab(index) => {
                if index < self.tabs.len() && index != self.active {
                    self.active = index;
                    self.active_tab_id.store(self.tabs[index].id, Ordering::Relaxed);
                    self.load_active_page();
                    self.render_tabs();
                    self.save_data();
                }
            }
            BrowserEvent::CloseTab(index) => self.close_tab(index),
            BrowserEvent::CloseActive => self.close_tab(self.active),
            BrowserEvent::PageLoaded(id, url) => {
                if let Some(index) = self.tabs.iter().position(|tab| tab.id == id) {
                    if index == self.active && !url.starts_with("about:") {
                        self.add_history(index, url);
                        self.render_tabs();
                    }
                }
            }
            BrowserEvent::TitleChanged(id, title) => {
                if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == id) {
                    tab.title = title.clone();
                    if let Some(entry) = self.data.history.iter_mut().rev().find(|entry| entry.url == tab.url) {
                        entry.title = title;
                    }
                    if self.tabs.get(self.active).map(|tab| tab.id) == Some(id) {
                        self.save_data();
                        self.render_tabs();
                    }
                }
            }
            BrowserEvent::Bookmark => self.bookmark_current(),
            BrowserEvent::RemoveBookmark(index) => {
                if index < self.data.bookmarks.len() {
                    self.data.bookmarks.remove(index);
                    self.save_data();
                    self.render_panel("bookmarks");
                }
            }
            BrowserEvent::ShowPanel(mode) => self.render_panel(&mode),
            BrowserEvent::SetSearchEngine(engine) => {
                if ["yandex", "google", "duckduckgo"].contains(&engine.as_str()) {
                    self.data.search_engine = engine;
                    self.save_data();
                    self.render_panel("settings");
                }
            }
            BrowserEvent::ClearHistory => {
                self.data.history.clear();
                self.save_data();
                self.render_panel("history");
            }
        }
    }
}

fn ipc_event(message: &str) -> Option<BrowserEvent> {
    if let Some(value) = message.strip_prefix("navigate:") { return Some(BrowserEvent::Navigate(percent_decode(value))); }
    if let Some(value) = message.strip_prefix("open:") { return Some(BrowserEvent::Open(percent_decode(value))); }
    if let Some(value) = message.strip_prefix("switch:") { return value.parse().ok().map(BrowserEvent::SwitchTab); }
    if let Some(value) = message.strip_prefix("close:") { return value.parse().ok().map(BrowserEvent::CloseTab); }
    if let Some(value) = message.strip_prefix("unbookmark:") { return value.parse().ok().map(BrowserEvent::RemoveBookmark); }
    if let Some(value) = message.strip_prefix("show:") { return Some(BrowserEvent::ShowPanel(value.into())); }
    if let Some(value) = message.strip_prefix("searchengine:") { return Some(BrowserEvent::SetSearchEngine(value.into())); }
    Some(match message {
        "back" => BrowserEvent::Back,
        "forward" => BrowserEvent::Forward,
        "reload" => BrowserEvent::Reload,
        "home" => BrowserEvent::Home,
        "newtab" => BrowserEvent::NewTab,
        "closeactive" => BrowserEvent::CloseActive,
        "bookmark" => BrowserEvent::Bookmark,
        "clearhistory" => BrowserEvent::ClearHistory,
        _ => return None,
    })
}

impl ApplicationHandler<BrowserEvent> for BrowserApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() { return; }
        let attrs = Window::default_attributes()
            .with_title("ЯRust — браузер")
            .with_inner_size(LogicalSize::new(1180.0, 760.0))
            .with_min_inner_size(LogicalSize::new(720.0, 480.0));
        let window = match event_loop.create_window(attrs) {
            Ok(window) => window,
            Err(error) => {
                eprintln!("Ошибка создания окна: {error}");
                event_loop.exit();
                return;
            }
        };
        self.window = Some(window);

        let mut restored_urls: Vec<String> = self.data.session_urls.iter()
            .filter(|url| !url.trim().is_empty())
            .take(MAX_TABS)
            .cloned()
            .collect();
        if restored_urls.is_empty() { restored_urls.push(HOME_URL.to_string()); }

        self.tabs.clear();
        for url in restored_urls {
            let id = self.next_tab_id;
            self.next_tab_id += 1;
            self.tabs.push(Tab::new(id, url));
        }
        self.active = self.data.active_index.min(self.tabs.len().saturating_sub(1));
        let active_id = self.tabs[self.active].id;
        let restore_url = self.tabs[self.active].url.clone();
        self.active_tab_id.store(active_id, Ordering::Relaxed);
        self.create_webview(event_loop, &restore_url);
        self.render_tabs();
        self.save_data();
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: BrowserEvent) {
        self.handle(event_loop, event);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                self.save_data();
                event_loop.exit();
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed
                    && self.modifiers.contains(ModifiersState::CONTROL) =>
            {
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::KeyL) => {
                        if let Some(view) = self.view.as_ref() {
                            let _ = view.evaluate_script("if(window.__yarustFocusAddress)window.__yarustFocusAddress();");
                        }
                    }
                    PhysicalKey::Code(KeyCode::KeyT) => { let _ = self.proxy.send_event(BrowserEvent::NewTab); }
                    PhysicalKey::Code(KeyCode::KeyW) => { let _ = self.proxy.send_event(BrowserEvent::CloseActive); }
                    _ => {}
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(window) = self.window.as_ref() {
                    let scale = window.scale_factor();
                    if let Some(view) = self.view.as_ref() {
                        let _ = view.set_bounds(Self::rect(
                            size.width as f64 / scale,
                            size.height as f64 / scale,
                        ));
                    }
                }
            }
            _ => {}
        }
    }
}

fn percent_encode(input: &str) -> String {
    let mut output = String::new();
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) { output.push(byte as char); }
        else { output.push_str(&format!("%{byte:02X}")); }
    }
    output
}

fn percent_decode(input: &str) -> String {
    fn hex_value(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    }

    let bytes = input.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) = (hex_value(bytes[index + 1]), hex_value(bytes[index + 2])) {
                output.push((high << 4) | low);
                index += 3;
                continue;
            }
        }
        output.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}

fn diagnostic_path() -> PathBuf {
    let base = env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(env::temp_dir);
    base.join("YandexRustPrivacy").join("browser.log")
}

fn log_diagnostic(message: &str) {
    let path = diagnostic_path();
    if let Some(parent) = path.parent() { let _ = fs::create_dir_all(parent); }
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let _ = writeln!(file, "[{timestamp}] {message}");
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        log_diagnostic(&format!("PANIC: {info}"));
    }));

    log_diagnostic("Запуск ЯRust");
    let event_loop = match EventLoop::<BrowserEvent>::with_user_event().build() {
        Ok(event_loop) => event_loop,
        Err(error) => {
            log_diagnostic(&format!("Не удалось создать цикл событий: {error}"));
            return;
        }
    };
    let proxy = event_loop.create_proxy();
    let mut app = BrowserApp::new(proxy);
    if let Err(error) = event_loop.run_app(&mut app) {
        log_diagnostic(&format!("Ошибка приложения: {error}"));
    }
    log_diagnostic("Завершение ЯRust");
}

#[cfg(test)]
mod tests {
    use super::{percent_decode, percent_encode};

    #[test]
    fn percent_decode_handles_russian_utf8() {
        assert_eq!(percent_decode("%D0%AFRust"), "ЯRust");
    }

    #[test]
    fn percent_decode_keeps_malformed_sequences_without_panicking() {
        assert_eq!(percent_decode("%ZZ%"), "%ZZ%");
    }

    #[test]
    fn percent_encode_and_decode_round_trip() {
        let value = "Поиск Яндекса: погода + новости";
        assert_eq!(percent_decode(&percent_encode(value)), value);
    }
}
