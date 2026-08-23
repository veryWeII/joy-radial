#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <atomic>
#include <thread>
#include <chrono>
#include <iostream>
#include <cstdio>
#include <string>

typedef void (*JoystickEventCallback)(const char* type, int vkCode, int dx, int dy, int button);
typedef void (*LogCallback)(const char* level, const char* msg);

static std::atomic<bool> g_isJoystickMode{false};
static std::atomic<bool> g_triggerDown{false};
static std::atomic<bool> g_cursorLocked{false};
static std::atomic<unsigned int> g_triggerVk{192}; // VK_OEM_3 (` / ~)
static std::atomic<bool> g_suppressNextTriggerUp{false};
static std::atomic<bool> g_hookEnabled{true};
static std::atomic<bool> g_ctrlToggleDown{false};
static std::atomic<int> g_fps{120};
static std::atomic<long long> g_throttleIntervalUs{8333}; // 120Hz 默认
static std::atomic<bool> g_watchdogRunning{false};
static std::thread g_watchdogThread;

static std::chrono::steady_clock::time_point g_lastMoveTime;
static std::atomic<int> g_accumDx{0};
static std::atomic<int> g_accumDy{0};

static JoystickEventCallback g_eventCb = nullptr;
static LogCallback g_logCb = nullptr;

static HHOOK g_keyboardHook = NULL;
static HHOOK g_mouseHook = NULL;
static HWND g_messageWindow = NULL;
static HINSTANCE g_hInstance = NULL;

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
    if (g_cursorLocked.exchange(false) || g_isJoystickMode.load()) {
        ClipCursor(NULL); // Windows 标准彻底释放全屏光标限制
        while (ShowCursor(TRUE) < 0); // 确保光标 100% 恢复可见
        g_hasLastRaw = false;
        g_accumDx.store(0);
        g_accumDy.store(0);
        CLog("INFO", "C++ InternalUnlock executed. Cursor unclipped & restored");
    }
    g_isJoystickMode.store(false);
    g_triggerDown.store(false);
    g_ctrlToggleDown.store(false);
    g_accumDx.store(0);
    g_accumDy.store(0);
}

static void InternalLock() {
    g_accumDx.store(0);
    g_accumDy.store(0);
    g_lastMoveTime = std::chrono::steady_clock::now();
    g_isJoystickMode.store(true);
    if (!g_cursorLocked.exchange(true)) {
        POINT pt;
        if (GetCursorPos(&pt)) {
            g_lastRawX = pt.x;
            g_lastRawY = pt.y;
            g_hasLastRaw = true;
            RECT rect = { pt.x, pt.y, pt.x + 1, pt.y + 1 };
            ClipCursor(&rect);
            char buf[256];
            snprintf(buf, sizeof(buf), "C++ InternalLock executed at (%ld, %ld). Cursor locked to 1x1 spot & hidden", pt.x, pt.y);
            CLog("INFO", buf);
        }
        while (ShowCursor(FALSE) >= 0);
    }
}

static bool IsModifierDown() {
    bool ctrlPressed = (GetAsyncKeyState(VK_CONTROL) & 0x8000) != 0;
    bool shiftPressed = (GetAsyncKeyState(VK_SHIFT) & 0x8000) != 0;
    bool altPressed = (GetAsyncKeyState(VK_MENU) & 0x8000) != 0;
    bool winPressed = ((GetAsyncKeyState(VK_LWIN) & 0x8000) != 0) || ((GetAsyncKeyState(VK_RWIN) & 0x8000) != 0);
    return ctrlPressed || shiftPressed || altPressed || winPressed;
}

static void WatchdogThreadProc() {
    while (g_watchdogRunning.load()) {
        if (g_isJoystickMode.load()) {
            if ((GetAsyncKeyState(VK_ESCAPE) & 0x8000) != 0) {
                g_suppressNextTriggerUp.store(true);
                InternalUnlock();
                DispatchJoystickEvent("cancel", 0, 0, 0, 0);
                CLog("WARN", "ESC Watchdog triggered: hardware unlock & cancel dispatched");
            }
        }
        std::this_thread::sleep_for(std::chrono::milliseconds(10));
    }
}

static LRESULT CALLBACK LowLevelKeyboardProc(int nCode, WPARAM wParam, LPARAM lParam) {
    if (nCode == HC_ACTION) {
        KBDLLHOOKSTRUCT* pkbhs = (KBDLLHOOKSTRUCT*)lParam;
        DWORD vkCode = pkbhs->vkCode;
        bool keyDown = (wParam == WM_KEYDOWN || wParam == WM_SYSKEYDOWN);
        bool keyUp = (wParam == WM_KEYUP || wParam == WM_SYSKEYUP);
        unsigned int triggerVk = g_triggerVk.load();

        if (keyUp) {
            if (vkCode == VK_CONTROL || vkCode == VK_LCONTROL || vkCode == VK_RCONTROL || vkCode == triggerVk) {
                g_ctrlToggleDown.store(false);
            }
        }
        if (vkCode == VK_ESCAPE && keyDown) {
            if (g_isJoystickMode.load() || g_triggerDown.load() || g_cursorLocked.load()) {
                g_suppressNextTriggerUp.store(true);
                InternalUnlock();
                DispatchJoystickEvent("cancel", 0, 0, 0, 0);
                return 1; // 拦截 ESC，防止打扰前台其他程序，并已彻底脱锁
            }
            return CallNextHookEx(g_keyboardHook, nCode, wParam, lParam);
        }

        if (vkCode == triggerVk) {
            bool isCtrlOnly = (GetAsyncKeyState(VK_CONTROL) & 0x8000) != 0 &&
                              (GetAsyncKeyState(VK_SHIFT) & 0x8000) == 0 &&
                              (GetAsyncKeyState(VK_MENU) & 0x8000) == 0 &&
                              (GetAsyncKeyState(VK_LWIN) & 0x8000) == 0 &&
                              (GetAsyncKeyState(VK_RWIN) & 0x8000) == 0;
            if (isCtrlOnly) {
                if (keyDown) {
                    bool isFirst = !g_ctrlToggleDown.exchange(true);
                    if (isFirst) {
                        bool nextState = !g_hookEnabled.load();
                        g_hookEnabled.store(nextState);
                        if (!nextState) {
                            InternalUnlock();
                        }
                        DispatchJoystickEvent("toggle_enabled", nextState ? 1 : 0, 0, 0, 0);
                    }
                } else if (keyUp) {
                    g_ctrlToggleDown.store(false);
                }
                return 1; // 吞噬该热键
            }

            if (keyUp) {
                g_ctrlToggleDown.store(false);
            }

            if (!g_hookEnabled.load()) {
                return CallNextHookEx(g_keyboardHook, nCode, wParam, lParam);
            }

            // 无论按下还是抬起，若带有修饰键（除纯 Ctrl 快速启停外，如 Alt、Shift、Win），一律不触发轮盘，直接放行给操作系统
            if (IsModifierDown()) {
                return CallNextHookEx(g_keyboardHook, nCode, wParam, lParam);
            }

            if (keyDown) {
                bool isFirstDown = !g_triggerDown.exchange(true);
                if (isFirstDown) {
                    g_suppressNextTriggerUp.store(false);
                    DispatchJoystickEvent("keydown", (int)vkCode, 0, 0, 0);
                }
            } else if (keyUp) {
                bool wasDown = g_triggerDown.exchange(false);
                if (wasDown || g_isJoystickMode.load()) {
                    InternalUnlock(); // C++ 本地保底立刻释放光标，防止 Rust 延迟
                    if (g_suppressNextTriggerUp.exchange(false)) {
                        CLog("INFO", "Trigger keyup suppressed due to ESC cancel");
                    } else {
                        DispatchJoystickEvent("keyup", (int)vkCode, 0, 0, 0); // 正常派发
                    }
                }
            }
        } else {
            if (keyUp && (vkCode == VK_CONTROL || vkCode == VK_LCONTROL || vkCode == VK_RCONTROL)) {
                g_ctrlToggleDown.store(false);
            }
            DispatchJoystickEvent(keyDown ? "keydown" : "keyup", (int)vkCode, 0, 0, 0);
        }

        if (g_isJoystickMode.load()) {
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
        BYTE stackBuffer[512];
        UINT dwSize = sizeof(stackBuffer);
        UINT bytesRead = GetRawInputData((HRAWINPUT)lParam, RID_INPUT, stackBuffer, &dwSize, sizeof(RAWINPUTHEADER));
        LPBYTE pData = stackBuffer;
        LPBYTE heapBuffer = nullptr;

        if (bytesRead == (UINT)-1 && dwSize > sizeof(stackBuffer)) {
            heapBuffer = new BYTE[dwSize];
            bytesRead = GetRawInputData((HRAWINPUT)lParam, RID_INPUT, heapBuffer, &dwSize, sizeof(RAWINPUTHEADER));
            pData = heapBuffer;
        }

        if (bytesRead != (UINT)-1 && bytesRead > 0) {
            RAWINPUT* raw = (RAWINPUT*)pData;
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
                    long long throttleUs = g_throttleIntervalUs.load();
                    if (throttleUs <= 0) {
                        DispatchJoystickEvent("joystickmove", 0, (int)dx, (int)dy, 0);
                    } else {
                        g_accumDx.fetch_add((int)dx);
                        g_accumDy.fetch_add((int)dy);
                        auto now = std::chrono::steady_clock::now();
                        auto elapsedUs = std::chrono::duration_cast<std::chrono::microseconds>(now - g_lastMoveTime).count();
                        if (elapsedUs >= throttleUs) {
                            int toSendDx = g_accumDx.exchange(0);
                            int toSendDy = g_accumDy.exchange(0);
                            if (toSendDx != 0 || toSendDy != 0) {
                                DispatchJoystickEvent("joystickmove", 0, toSendDx, toSendDy, 0);
                            }
                            g_lastMoveTime = now;
                        }
                    }
                }
            }
        }

        if (heapBuffer) {
            delete[] heapBuffer;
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

    g_watchdogRunning.store(false);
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
    g_ctrlToggleDown.store(false);
}
__declspec(dllexport) void set_hook_enabled(bool enable) {
    g_hookEnabled.store(enable);
    g_ctrlToggleDown.store(false);
    if (!enable) {
        InternalUnlock();
    }
}

__declspec(dllexport) bool is_hook_enabled() {
    return g_hookEnabled.load();
}

__declspec(dllexport) void set_joystick_mode(bool enable) {
    if (enable) {
        InternalLock();
    } else {
        InternalUnlock();
    }
}

__declspec(dllexport) void set_joystick_fps(int fps) {
    g_fps.store(fps);
    if (fps >= 144 || fps <= 0) {
        g_throttleIntervalUs.store(0); // 144Hz 直通无节流
    } else if (fps >= 120) {
        g_throttleIntervalUs.store(8333); // 120Hz (~8.33ms)
    } else {
        g_throttleIntervalUs.store(16666); // 60Hz (~16.66ms)
    }
    char buf[128];
    snprintf(buf, sizeof(buf), "C++ joystick FPS set to %d (interval: %lld us)", fps, g_throttleIntervalUs.load());
    CLog("INFO", buf);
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
    if (g_watchdogRunning.load()) {
        g_watchdogRunning.store(false);
        if (g_watchdogThread.joinable()) {
            g_watchdogThread.join();
        }
    }
    g_watchdogRunning.store(true);
    g_watchdogThread = std::thread(WatchdogThreadProc);
    if (!g_hookThread.joinable()) {
        g_hookThread = std::thread(HookThreadProc);
    }
}

__declspec(dllexport) void stop_native_hook() {
    g_watchdogRunning.store(false);
    InternalUnlock();
    if (g_messageWindow) {
        PostMessage(g_messageWindow, WM_QUIT, 0, 0);
    }
    if (g_watchdogThread.joinable()) {
        g_watchdogThread.join();
    }
    if (g_hookThread.joinable()) {
        g_hookThread.join();
    }
}

}
