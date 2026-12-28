#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <wrl.h>
#include <WebView2.h>
#include <string>
#include <vector>
#include <cstdlib>
#include <cstring>

using Microsoft::WRL::ComPtr;
using Microsoft::WRL::Callback;
extern "C" char* yarust_normalize_address(const char* input);
extern "C" void yarust_free_string(char* value);

static HWND g_window{}, g_address{};
static WNDPROC g_old_edit_proc{};
static void navigate();
static LRESULT CALLBACK editproc(HWND h, UINT m, WPARAM w, LPARAM l) {
    if(m==WM_KEYDOWN && w==VK_RETURN) { navigate(); return 0; }
    return CallWindowProcW(g_old_edit_proc,h,m,w,l);
}
static ComPtr<ICoreWebView2Controller> g_controller;
static ComPtr<ICoreWebView2> g_webview;
static constexpr int BAR_HEIGHT = 76;

static std::string to_utf8(const std::wstring& s) {
    if (s.empty()) return {};
    int n=WideCharToMultiByte(CP_UTF8,0,s.c_str(),(int)s.size(),nullptr,0,nullptr,nullptr);
    std::string out(n,'\0'); WideCharToMultiByte(CP_UTF8,0,s.c_str(),(int)s.size(),out.data(),n,nullptr,nullptr); return out;
}
static std::wstring to_wide(const std::string& s) {
    if (s.empty()) return {};
    int n=MultiByteToWideChar(CP_UTF8,0,s.c_str(),(int)s.size(),nullptr,0);
    std::wstring out(n,L'\0'); MultiByteToWideChar(CP_UTF8,0,s.c_str(),(int)s.size(),out.data(),n); return out;
}
static void navigate() {
    int n=GetWindowTextLengthW(g_address); std::wstring input(n+1,L'\0');
    GetWindowTextW(g_address,input.data(),n+1); input.resize(n);
    auto utf8=to_utf8(input); char* normalized=yarust_normalize_address(utf8.c_str());
    if(normalized && g_webview) g_webview->Navigate(to_wide(normalized).c_str());
    if(normalized) yarust_free_string(normalized);
}
static void layout() {
    RECT r{}; GetClientRect(g_window,&r);
    MoveWindow(g_address,18,18,r.right-36,38,TRUE);
    if(g_controller) { RECT b{0,BAR_HEIGHT,r.right,r.bottom}; g_controller->put_Bounds(b); }
}
static LRESULT CALLBACK wndproc(HWND h, UINT m, WPARAM w, LPARAM l) {
    if(m==WM_SIZE) { layout(); return 0; }
    if(m==WM_COMMAND && LOWORD(w)==1001 && HIWORD(w)==EN_KILLFOCUS) return 0;
    if(m==WM_KEYDOWN && w==VK_RETURN && GetFocus()==g_address) { navigate(); return 0; }
    if(m==WM_DESTROY) { PostQuitMessage(0); return 0; }
    return DefWindowProcW(h,m,w,l);
}
int WINAPI wWinMain(HINSTANCE instance,HINSTANCE, PWSTR,int show) {
    CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);
    WNDCLASSW wc{}; wc.lpfnWndProc=wndproc; wc.hInstance=instance; wc.lpszClassName=L"YandexRustHybridWindow"; wc.hCursor=LoadCursor(nullptr,IDC_ARROW); wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);
    RegisterClassW(&wc);
    g_window=CreateWindowExW(0,wc.lpszClassName,L"YandexRust — C++ + Rust",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,1200,800,nullptr,nullptr,instance,nullptr);
    g_address=CreateWindowExW(WS_EX_CLIENTEDGE,L"EDIT",L"https://ya.ru",WS_CHILD|WS_VISIBLE|ES_AUTOHSCROLL,18,18,800,38,g_window,(HMENU)1001,instance,nullptr);
    g_old_edit_proc=(WNDPROC)SetWindowLongPtrW(g_address,GWLP_WNDPROC,(LONG_PTR)editproc);
    ShowWindow(g_window,show); UpdateWindow(g_window);
    CreateCoreWebView2EnvironmentWithOptions(nullptr,nullptr,nullptr,
      Callback<ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler>(
       [](HRESULT hr, ICoreWebView2Environment* env)->HRESULT {
        if(FAILED(hr)||!env) return hr;
        return env->CreateCoreWebView2Controller(g_window,
          Callback<ICoreWebView2CreateCoreWebView2ControllerCompletedHandler>(
           [](HRESULT result, ICoreWebView2Controller* controller)->HRESULT {
            if(FAILED(result)||!controller) return result;
            g_controller=controller; g_controller->get_CoreWebView2(&g_webview); layout();
            g_webview->Navigate(L"https://ya.ru"); return S_OK;
           }).Get());
       }).Get());
    MSG msg{}; while(GetMessageW(&msg,nullptr,0,0)>0) { TranslateMessage(&msg); DispatchMessageW(&msg); }
    g_webview.Reset(); g_controller.Reset(); CoUninitialize(); return 0;
}
