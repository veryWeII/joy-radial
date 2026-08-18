#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <atomic>
#include <thread>
#include <iostream>
#include <cstdio>
#include <string>
typedef void (*JoystickEventCallback)(const char* type, int vkCode, int dx, int dy, int button);
typedef void (*LogCallback)(const char* level, const char* msg);

static std::atomic<bool> g_isJoystickMode{false};
static std::atomic<bool> g_triggerDown{false};
static std::atomic<unsigned int> g_triggerVk{192}; // VK_OEM_3 (` / ~)
static JoystickEventCallback g_eventCb = nullptr;
static LogCallback g_logCb = nullptr;

static HHOOK g_keyboardHook = NULL;
static HHOOK g_mouseHook = NULL;
static HWND g_messageWindow = NULL;
static HINSTANCE g_hInstance = NULL;

static RECT g_originalClipRect = {0, 0, 0, 0};

static LONG g_lastRawX = 0;
static LONG g_lastRawY = 0;
static bool g_hasLastRaw = false;
static void CLog(const char* level, const char* msg) {
    if (g_logCb) {
        g_logCb(level, msg);
    }
}
static void DispatchJoystickEvent(const char* type, int vkCode, int dx, int dy, int button) {
    if (!g_eventCb) {
        return;
    }
    g_eventCb(type, vkCode, dx, dy, button);
}


static void InternalUnlock() {
    if (g_isJoystickMode.exchange(false)) {
        ClipCursor(&g_originalClipRect);
        while (ShowCursor(TRUE) < 0);
        g_hasLastRaw = false;
        CLog("INFO", "C++ InternalUnlock executed. Cursor unclipped & restored");
    }
}

static void InternalLock() {
    if (!g_isJoystickMode.exchange(true)) {
        GetClipCursor(&g_originalClipRect);

        POINT pt;
        GetCursorPos(&pt);
        g_lastRawX = pt.x;
        g_lastRawY = pt.y;
        g_hasLastRaw = true;

        RECT lockRect = {pt.x, pt.y, pt.x + 1, pt.y + 1};
        ClipCursor(&lockRect); // Lock physical cursor to 1x1 spot

        while (ShowCursor(FALSE) >= 0); // Hide cursor

        char buf[256];
        snprintf(buf, sizeof(buf), "C++ InternalLock executed at (%ld, %ld). Cursor locked to 1x1 spot & hidden", pt.x, pt.y);
        CLog("INFO", buf);
    }
}

static bool IsModifierDown() {
    bool ctrlPressed = (GetAsyncKeyState(VK_CONTROL) & 0x8000) != 0;
    bool shiftPressed = (GetAsyncKeyState(VK_SHIFT) & 0x8000) != 0;
    bool altPressed = (GetAsyncKeyState(VK_MENU) & 0x8000) != 0;
    return ctrlPressed || shiftPressed || altPressed;
}

static LRESULT CALLBACK LowLevelKeyboardProc(int nCode, WPARAM wParam, LPARAM lParam) {
    if (nCode == HC_ACTION) {
        KBDLLHOOKSTRUCT* pkbhs = (KBDLLHOOKSTRUCT*)lParam;
        DWORD vkCode = pkbhs->vkCode;
        bool keyDown = (wParam == WM_KEYDOWN || wParam == WM_SYSKEYDOWN);
        bool keyUp = (wParam == WM_KEYUP || wParam == WM_SYSKEYUP);
        unsigned int triggerVk = g_triggerVk.load();

        static bool s_keyState[256] = {false};
        bool isRepeat = false;
        if (keyDown) {
            if (vkCode < 256) {
                isRepeat = s_keyState[vkCode];
                s_keyState[vkCode] = true;
            }
        } else if (keyUp) {
            if (vkCode < 256) {
                s_keyState[vkCode] = false;
            }
        }
        bool curTriggerDown = g_triggerDown.load();


        if (vkCode == triggerVk) {
            if (keyDown) {
                bool isFirstDown = !g_triggerDown.exchange(true);
                if (isFirstDown) {
                    DispatchJoystickEvent("keydown", (int)vkCode, 0, 0, 0);
                }
            } else if (keyUp) {
                bool wasDown = g_triggerDown.exchange(false);
                if (wasDown) {
                    DispatchJoystickEvent("keyup", (int)vkCode, 0, 0, 0);
                }
            }
        } else {
            DispatchJoystickEvent(keyDown ? "keydown" : "keyup", (int)vkCode, 0, 0, 0);
        }

        if (g_isJoystickMode.load()) {
            if (vkCode == VK_ESCAPE && keyDown) {
                g_triggerDown.store(false);
                InternalUnlock();
                DispatchJoystickEvent("cancel", 0, 0, 0, 0);
                return CallNextHookEx(g_keyboardHook, nCode, wParam, lParam);
            }
            if (vkCode == triggerVk && keyUp) {
                return CallNextHookEx(g_keyboardHook, nCode, wParam, lParam);
            }
            return 1; // Swallow other keys (and repeated trigger keydown) while in joystick mode
        }

        if (vkCode == triggerVk && keyDown) {
            if (!IsModifierDown()) {
                return 1; // Swallow trigger keydown so it doesn't leak to app
            }
        }
    }
    return CallNextHookEx(g_keyboardHook, nCode, wParam, lParam);
}

static LRESULT CALLBACK LowLevelMouseProc(int nCode, WPARAM wParam, LPARAM lParam) {
    if (nCode == HC_ACTION && g_isJoystickMode.load()) {
        MSLLHOOKSTRUCT* pmslhs = (MSLLHOOKSTRUCT*)lParam;

        if (wParam == WM_MOUSEMOVE) {
            return CallNextHookEx(g_mouseHook, nCode, wParam, lParam);
        }

        if (wParam == WM_LBUTTONDOWN) DispatchJoystickEvent("mousedown", 0, 0, 0, 1);
        else if (wParam == WM_LBUTTONUP) DispatchJoystickEvent("mouseup", 0, 0, 0, 1);
        else if (wParam == WM_RBUTTONDOWN) DispatchJoystickEvent("mousedown", 0, 0, 0, 2);
        else if (wParam == WM_RBUTTONUP) DispatchJoystickEvent("mouseup", 0, 0, 0, 2);
        else if (wParam == WM_MBUTTONDOWN) DispatchJoystickEvent("mousedown", 0, 0, 0, 3);
        else if (wParam == WM_MBUTTONUP) DispatchJoystickEvent("mouseup", 0, 0, 0, 3);
        else if (wParam == WM_MOUSEWHEEL) {
            short delta = (short)HIWORD(pmslhs->mouseData);
            int deltaY = (delta > 0) ? 1 : -1;
            DispatchJoystickEvent("mousewheel", 0, 0, deltaY, 0);
        }
        return 1; // Swallow mouse clicks while in joystick mode
    }
    return CallNextHookEx(g_mouseHook, nCode, wParam, lParam);
}


static LRESULT CALLBACK RawInputWindowProc(HWND hwnd, UINT uMsg, WPARAM wParam, LPARAM lParam) {

    if (uMsg == WM_INPUT) {
        UINT dwSize = 0;
        GetRawInputData((HRAWINPUT)lParam, RID_INPUT, NULL, &dwSize, sizeof(RAWINPUTHEADER));
        if (dwSize > 0) {
            LPBYTE lpb = new BYTE[dwSize];
            if (GetRawInputData((HRAWINPUT)lParam, RID_INPUT, lpb, &dwSize, sizeof(RAWINPUTHEADER)) == dwSize) {
                RAWINPUT* raw = (RAWINPUT*)lpb;
                if (raw->header.dwType == RIM_TYPEMOUSE) {
                    long dx = 0;
                    long dy = 0;
                    USHORT flags = raw->data.mouse.usFlags;

                    if (flags & MOUSE_MOVE_ABSOLUTE) {
                        long currentX = raw->data.mouse.lLastX;
                        long currentY = raw->data.mouse.lLastY;
                        if (g_hasLastRaw) {
                            dx = currentX - g_lastRawX;
                            dy = currentY - g_lastRawY;
                        }
                        g_lastRawX = currentX;
                        g_lastRawY = currentY;
                        g_hasLastRaw = true;
                    } else {
                        dx = raw->data.mouse.lLastX;
                        dy = raw->data.mouse.lLastY;
                    }

                    if (g_isJoystickMode.load() && (dx != 0 || dy != 0)) {
                        DispatchJoystickEvent("joystickmove", 0, (int)dx, (int)dy, 0);
                    }
                }
            }
            delete[] lpb;
        }
        return 0;
    }
    return DefWindowProc(hwnd, uMsg, wParam, lParam);
}

static void HookThreadProc() {
    g_hInstance = GetModuleHandle(NULL);

    WNDCLASSW wc = {0};
    wc.lpfnWndProc = RawInputWindowProc;
    wc.hInstance = g_hInstance;
    wc.lpszClassName = L"RawInputWindowClass";
    RegisterClassW(&wc);

    g_messageWindow = CreateWindowExW(
        0,
        L"RawInputWindowClass",
        L"RawInputWin",
        0,
        0, 0, 0, 0,
        HWND_MESSAGE, NULL, g_hInstance, NULL
    );

    RAWINPUTDEVICE rid;
    rid.usUsagePage = 0x01;
    rid.usUsage = 0x02; // Mouse
    rid.dwFlags = RIDEV_INPUTSINK;
    rid.hwndTarget = g_messageWindow;
    if (!RegisterRawInputDevices(&rid, 1, sizeof(rid))) {
        char buf[128];
        snprintf(buf, sizeof(buf), "C++ RegisterRawInputDevices failed, error=%ld", GetLastError());
        CLog("ERROR", buf);
    } else {
        CLog("INFO", "C++ RegisterRawInputDevices registered successfully with HWND_MESSAGE");
    }


    g_keyboardHook = SetWindowsHookEx(WH_KEYBOARD_LL, LowLevelKeyboardProc, g_hInstance, 0);
    g_mouseHook = SetWindowsHookEx(WH_MOUSE_LL, LowLevelMouseProc, g_hInstance, 0);

    CLog("INFO", "C++ Native Hook thread started with WH_KEYBOARD_LL & WH_MOUSE_LL");

    MSG msg;
    while (GetMessage(&msg, NULL, 0, 0) > 0) {
        TranslateMessage(&msg);
        DispatchMessage(&msg);
    }

    InternalUnlock();
    if (g_keyboardHook) UnhookWindowsHookEx(g_keyboardHook);
    if (g_mouseHook) UnhookWindowsHookEx(g_mouseHook);
    if (g_messageWindow) DestroyWindow(g_messageWindow);
    g_keyboardHook = NULL;
    g_mouseHook = NULL;
    g_messageWindow = NULL;
    CLog("INFO", "C++ Native Hook thread terminated");
}

static std::thread g_hookThread;

extern "C" {

__declspec(dllexport) void set_trigger_vk(unsigned int vk) {
    g_triggerVk.store(vk);
    g_triggerDown.store(false);
}

__declspec(dllexport) void set_joystick_mode(bool enable) {
    if (enable) {
        InternalLock();
    } else {
        InternalUnlock();
    }
}

__declspec(dllexport) void lock_mouse_cursor(int left, int top, int right, int bottom, int center_x, int center_y) {
    (void)left; (void)top; (void)right; (void)bottom; (void)center_x; (void)center_y;
}

__declspec(dllexport) void unlock_mouse_cursor() {
    InternalUnlock();
}

__declspec(dllexport) void start_native_hook(JoystickEventCallback event_cb, LogCallback log_cb) {
    g_eventCb = event_cb;
    g_logCb = log_cb;
    if (!g_hookThread.joinable()) {
        g_hookThread = std::thread(HookThreadProc);
    }
}

__declspec(dllexport) void stop_native_hook() {
    InternalUnlock();
    if (g_messageWindow) {
        PostMessage(g_messageWindow, WM_QUIT, 0, 0);
    }
    if (g_hookThread.joinable()) {
        g_hookThread.join();
    }
}

}
