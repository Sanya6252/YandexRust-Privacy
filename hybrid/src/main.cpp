#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <wrl.h>
#include <WebView2.h>
#include <string>
#include <vector>
#include <cstdlib>
#include <cstring>
#include <algorithm>

using Microsoft::WRL::ComPtr;
using Microsoft::WRL::Callback;
extern "C" char* yarust_normalize_address(const char* input);
extern "C" void yarust_free_string(char* value);

static HWND g_window{}, g_address{}, g_status{};
static WNDPROC g_old_edit_proc{};
static ComPtr<ICoreWebView2Controller> g_controller;
static ComPtr<ICoreWebView2> g_webview;
static constexpr int TOOLBAR_H=52, TABS_H=38, CONTENT_TOP=94;
static constexpr int ID_ADDRESS=1001, ID_BACK=1101, ID_FORWARD=1102, ID_RELOAD=1103, ID_HOME=1104, ID_ALICE=1105, ID_VOICE=1106, ID_SCREENSHOT=1107, ID_NEW_TAB=1200, ID_TAB_LEFT=1201, ID_TAB_RIGHT=1202, ID_TAB_BASE=2000;
struct Tab { std::wstring title; std::wstring url; };
static std::vector<Tab> g_tabs;
static size_t g_active=0;
static std::vector<HWND> g_tab_buttons;\nstatic EventRegistrationToken g_navigation_token{};

static std::string to_utf8(const std::wstring& s) {
    if(s.empty()) return {};
    int n=WideCharToMultiByte(CP_UTF8,0,s.c_str(),(int)s.size(),nullptr,0,nullptr,nullptr);
    std::string out(n,'\0'); WideCharToMultiByte(CP_UTF8,0,s.c_str(),(int)s.size(),out.data(),n,nullptr,nullptr); return out;
}
static std::wstring to_wide(const std::string& s) {
    if(s.empty()) return {};
    int n=MultiByteToWideChar(CP_UTF8,0,s.c_str(),(int)s.size(),nullptr,0);
    std::wstring out(n,L'\0'); MultiByteToWideChar(CP_UTF8,0,s.c_str(),(int)s.size(),out.data(),n); return out;
}
static void set_status(const wchar_t* value) { if(g_status) SetWindowTextW(g_status,value); }
static void sync_address() {
    if(g_active<g_tabs.size() && g_address) SetWindowTextW(g_address,g_tabs[g_active].url.c_str());
}
static void navigate_to(const std::wstring& value) {
    if(g_active>=g_tabs.size() || !g_webview) return;
    auto utf8=to_utf8(value); char* normalized=yarust_normalize_address(utf8.c_str());
    if(normalized) {
        auto url=to_wide(normalized);
        g_tabs[g_active].url=url;
        g_webview->Navigate(url.c_str());
        yarust_free_string(normalized);
    }
}
static void navigate() {
    int n=GetWindowTextLengthW(g_address);
    std::wstring input(n+1,L'\0'); GetWindowTextW(g_address,input.data(),n+1); input.resize(n);
    navigate_to(input);
}
static void create_tab_buttons() {
    for(HWND h:g_tab_buttons) DestroyWindow(h);
    g_tab_buttons.clear();
    for(size_t i=0;i<g_tabs.size();++i) {
        std::wstring label=(i==g_active?L"● ":L"")+g_tabs[i].title;
        if(label.size()>24) label=label.substr(0,21)+L"...";
        HWND b=CreateWindowW(L"BUTTON",label.c_str(),WS_CHILD|WS_VISIBLE|BS_PUSHBUTTON,
            0,0,120,30,g_window,(HMENU)(INT_PTR)(ID_TAB_BASE+(int)i),GetModuleHandleW(nullptr),nullptr);
        g_tab_buttons.push_back(b);
    }
}
static void layout() {
    if(!g_window) return;
    RECT r{}; GetClientRect(g_window,&r); int w=r.right;
    const int navW=36;
    MoveWindow(GetDlgItem(g_window,ID_BACK),8,8,navW,34,TRUE);
    MoveWindow(GetDlgItem(g_window,ID_FORWARD),46,8,navW,34,TRUE);
    MoveWindow(GetDlgItem(g_window,ID_RELOAD),84,8,navW,34,TRUE);
    MoveWindow(GetDlgItem(g_window,ID_HOME),122,8,navW,34,TRUE);
    MoveWindow(g_address,166,8,std::max(180,w-166-300),34,TRUE);
    MoveWindow(GetDlgItem(g_window,ID_ALICE),w-294,8,78,34,TRUE);
    MoveWindow(GetDlgItem(g_window,ID_VOICE),w-212,8,76,34,TRUE);
    MoveWindow(GetDlgItem(g_window,ID_SCREENSHOT),w-132,8,124,34,TRUE);
    int x=8;
    for(HWND b:g_tab_buttons) {
        MoveWindow(b,x,TOOLBAR_H+3,150,30,TRUE); x+=154;
    }
    MoveWindow(GetDlgItem(g_window,ID_NEW_TAB),x,TOOLBAR_H+3,36,30,TRUE);\n    MoveWindow(GetDlgItem(g_window,ID_TAB_LEFT),x+40,TOOLBAR_H+3,34,30,TRUE);\n    MoveWindow(GetDlgItem(g_window,ID_TAB_RIGHT),x+78,TOOLBAR_H+3,34,30,TRUE);
    MoveWindow(g_status,8,r.bottom-22,w-16,18,TRUE);
    if(g_controller) { RECT bounds{0,CONTENT_TOP,w,r.bottom-22}; g_controller->put_Bounds(bounds); }
}
static void add_tab() {
    g_tabs.push_back({L"Новая вкладка",L"https://ya.ru"});
    g_active=g_tabs.size()-1; create_tab_buttons(); sync_address(); layout();
    if(g_webview) g_webview->Navigate(g_tabs[g_active].url.c_str());
}
static void select_tab(size_t index) {
    if(index>=g_tabs.size()) return;
    g_active=index; create_tab_buttons(); sync_address(); layout();
    if(g_webview) g_webview->Navigate(g_tabs[g_active].url.c_str());
}
static void close_tab() {
    if(g_tabs.size()<=1) { add_tab(); return; }
    g_tabs.erase(g_tabs.begin()+g_active);
    if(g_active>=g_tabs.size()) g_active=g_tabs.size()-1;
    create_tab_buttons(); sync_address(); layout();
    if(g_webview) g_webview->Navigate(g_tabs[g_active].url.c_str());
}
static void reorder_tab(int delta) {
    if(g_tabs.size()<2) return;
    int target=(int)g_active+delta;
    if(target<0 || target>=(int)g_tabs.size()) return;
    std::swap(g_tabs[g_active],g_tabs[target]); g_active=(size_t)target;
    create_tab_buttons(); sync_address(); layout();
    if(g_webview) g_webview->Navigate(g_tabs[g_active].url.c_str());
}
static LRESULT CALLBACK editproc(HWND h,UINT m,WPARAM w,LPARAM l) {
    if(m==WM_KEYDOWN && w==VK_RETURN) { navigate(); return 0; }
    return CallWindowProcW(g_old_edit_proc,h,m,w,l);
}
static LRESULT CALLBACK wndproc(HWND h,UINT m,WPARAM w,LPARAM l) {
    if(m==WM_SIZE) { layout(); return 0; }
    if(m==WM_COMMAND) {
        int id=LOWORD(w);
        if(id==ID_BACK && g_webview) g_webview->GoBack();
        else if(id==ID_FORWARD && g_webview) g_webview->GoForward();
        else if(id==ID_RELOAD && g_webview) g_webview->Reload();
        else if(id==ID_HOME) navigate_to(L"https://ya.ru");
        else if(id==ID_NEW_TAB) add_tab();\n        else if(id==ID_TAB_LEFT) reorder_tab(-1);\n        else if(id==ID_TAB_RIGHT) reorder_tab(1);
        else if(id==ID_ALICE) set_status(L"Алиса AI: подключение чата и API будет добавлено следующим этапом.");
        else if(id==ID_VOICE) set_status(L"Голосовой ввод: требуется подключение распознавания речи.");
        else if(id==ID_SCREENSHOT) set_status(L"Скриншоты для Алисы: выделение области и передача в чат ещё не реализованы.");
        else if(id>=ID_TAB_BASE && id<ID_TAB_BASE+(int)g_tabs.size()) select_tab((size_t)(id-ID_TAB_BASE));
        return 0;
    }
    if(m==WM_KEYDOWN) {
        bool ctrl=(GetKeyState(VK_CONTROL)&0x8000)!=0;
        bool shift=(GetKeyState(VK_SHIFT)&0x8000)!=0;
        if(ctrl && w=='T') { add_tab(); return 0; }
        if(ctrl && w=='W') { close_tab(); return 0; }
        if(ctrl && w==VK_TAB) { select_tab((g_active+1)%g_tabs.size()); return 0; }
        if(ctrl && shift && w==VK_LEFT) { reorder_tab(-1); return 0; }
        if(ctrl && shift && w==VK_RIGHT) { reorder_tab(1); return 0; }
    }
    if(m==WM_DESTROY) { PostQuitMessage(0); return 0; }
    return DefWindowProcW(h,m,w,l);
}
int WINAPI wWinMain(HINSTANCE instance,HINSTANCE,PWSTR,int show) {
    CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);
    WNDCLASSW wc{}; wc.lpfnWndProc=wndproc; wc.hInstance=instance; wc.lpszClassName=L"YandexRustHybridWindow";
    wc.hCursor=LoadCursor(nullptr,IDC_ARROW); wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1); RegisterClassW(&wc);
    g_window=CreateWindowExW(0,wc.lpszClassName,L"YandexRust Privacy",WS_OVERLAPPEDWINDOW,
        CW_USEDEFAULT,CW_USEDEFAULT,1280,820,nullptr,nullptr,instance,nullptr);
    auto button=[&](const wchar_t* text,int id) {
        return CreateWindowW(L"BUTTON",text,WS_CHILD|WS_VISIBLE|BS_PUSHBUTTON,0,0,40,34,g_window,(HMENU)(INT_PTR)id,instance,nullptr);
    };
    button(L"←",ID_BACK); button(L"→",ID_FORWARD); button(L"↻",ID_RELOAD); button(L"⌂",ID_HOME);
    g_address=CreateWindowExW(WS_EX_CLIENTEDGE,L"EDIT",L"https://ya.ru",WS_CHILD|WS_VISIBLE|ES_AUTOHSCROLL,
        166,8,700,34,g_window,(HMENU)(INT_PTR)ID_ADDRESS,instance,nullptr);
    g_old_edit_proc=(WNDPROC)SetWindowLongPtrW(g_address,GWLP_WNDPROC,(LONG_PTR)editproc);
    button(L"Алиса AI",ID_ALICE); button(L"Голос",ID_VOICE); button(L"Скриншот",ID_SCREENSHOT);
    button(L"+",ID_NEW_TAB); button(L"◀",ID_TAB_LEFT); button(L"▶",ID_TAB_RIGHT);
    g_status=CreateWindowW(L"STATIC",L"Готово",WS_CHILD|WS_VISIBLE,8,0,500,18,g_window,nullptr,instance,nullptr);
    g_tabs.push_back({L"Яндекс",L"https://ya.ru"}); create_tab_buttons();
    ShowWindow(g_window,show); UpdateWindow(g_window); layout();
    CreateCoreWebView2EnvironmentWithOptions(nullptr,nullptr,nullptr,
      Callback<ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler>(
       [](HRESULT hr,ICoreWebView2Environment* env)->HRESULT {
        if(FAILED(hr)||!env) return hr;
        return env->CreateCoreWebView2Controller(g_window,
          Callback<ICoreWebView2CreateCoreWebView2ControllerCompletedHandler>(
           [](HRESULT result,ICoreWebView2Controller* controller)->HRESULT {
            if(FAILED(result)||!controller) return result;
            g_controller=controller; g_controller->get_CoreWebView2(&g_webview);
            g_webview->add_NavigationCompleted(Callback<ICoreWebView2NavigationCompletedEventHandler>(
              [](ICoreWebView2*,ICoreWebView2NavigationCompletedEventArgs*)->HRESULT {
                if(g_webview && g_active<g_tabs.size()) {
                    LPWSTR uri=nullptr;
                    if(SUCCEEDED(g_webview->get_Source(&uri)) && uri) {
                        g_tabs[g_active].url=uri; sync_address(); CoTaskMemFree(uri);
                    }
                }
                return S_OK;
              }).Get(),&g_navigation_token);
            layout(); if(!g_tabs.empty()) g_webview->Navigate(g_tabs[g_active].url.c_str());
            return S_OK;
           }).Get());
       }).Get());
    MSG msg{}; while(GetMessageW(&msg,nullptr,0,0)>0) { TranslateMessage(&msg); DispatchMessageW(&msg); }
    g_webview.Reset(); g_controller.Reset(); CoUninitialize(); return 0;
}
