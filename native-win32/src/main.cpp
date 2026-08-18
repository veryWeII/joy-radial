#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif

#include <windows.h>
#include <objidl.h>
#include <olectl.h>
#include <d2d1_1.h>
#include <d3d11.h>
#include <dcomp.h>
#include <dwrite.h>
#include <dxgi1_2.h>
#include <shellapi.h>
#include <tlhelp32.h>
#include <wincodec.h>
#include <wrl/client.h>

#include <algorithm>
#include <cctype>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cwchar>
#include <cwctype>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <limits>
#include <map>
#include <optional>
#include <sstream>
#include <string>
#include <vector>

#pragma comment(lib, "user32.lib")
#pragma comment(lib, "gdi32.lib")
#pragma comment(lib, "d2d1.lib")
#pragma comment(lib, "d3d11.lib")
#pragma comment(lib, "dcomp.lib")
#pragma comment(lib, "dwrite.lib")
#pragma comment(lib, "dxgi.lib")
#pragma comment(lib, "shell32.lib")

using Microsoft::WRL::ComPtr;

namespace {

constexpr wchar_t kMessageClass[] = L"RadialNativeMessageWindow";
constexpr wchar_t kOverlayClass[] = L"RadialNativeOverlayWindow";
constexpr wchar_t kShutdownEventPrefix[] = L"Local\\RadialNativeLowResourceWheelShutdown_";
constexpr UINT kTrayMessage = WM_APP + 7;
constexpr UINT kShutdownMessage = WM_APP + 8;
constexpr UINT kTrayExitCommand = 1001;
constexpr UINT_PTR kDecayTimer = 1;
constexpr DWORD kDefaultTriggerVk = VK_OEM_3;
constexpr double kPi = 3.14159265358979323846;
constexpr double kDeadzone = 50.0;
constexpr double kSettleRadius = 70.0;
constexpr double kMaxRadius = 130.0;
constexpr int kFallbackWheelSize = 400;
constexpr int kOverlayPadding = 80;
constexpr FLOAT kWheelScaleMin = 0.75f;
constexpr FLOAT kWheelScaleMax = 1.5f;
constexpr FLOAT kActiveGrowthScaleMin = 0.75f;
constexpr FLOAT kActiveGrowthScaleMax = 1.5f;
constexpr double kDefaultInputSensitivity = 1.25;
constexpr double kDefaultTurnDamping = 0.58;
constexpr double kDefaultCrossDamping = 0.82;
constexpr DWORD kDefaultInputTickMs = 16;
constexpr DWORD kDefaultDecayDelayMs = 200;
constexpr double kDefaultDecayFactor = 0.94;
constexpr DWORD kSelectedTextCopyTimeoutMs = 320;
constexpr SIZE_T kMaxClipboardSnapshotBytes = 32 * 1024 * 1024;

struct Action {
    std::wstring name;
    std::wstring icon;
    std::wstring type;
    std::wstring url;
    std::wstring path;
    std::wstring processName;
    std::wstring text;
    std::string imageDataUrl;
    std::vector<WORD> shortcut;
    int wheelIndex = -1;
    int segmentIndex = -1;
    int slotIndex = 0;
    std::wstring clipboardSource;
};

struct Segment {
    std::wstring label;
    std::vector<Action> items;
};

struct Wheel {
    std::wstring name;
    std::wstring kind;
    std::wstring themeId;
    std::wstring skinId;
    std::vector<Segment> segments;
};

struct AppConfig {
    std::vector<Wheel> wheels;
};

struct NativeTheme {
    std::wstring id = L"midnight";
    FLOAT size = static_cast<FLOAT>(kFallbackWheelSize);
    FLOAT outerRadius = 180.0f;
    FLOAT centerRadius = 90.0f;
    FLOAT angularPadding = 1.0f;
    FLOAT selectedOuterGrowth = 15.0f;
    FLOAT selectedInnerGrowth = 5.0f;
    FLOAT animationDurationMs = 150.0f;
    D2D1_COLOR_F segment = D2D1::ColorF(24.0f / 255.0f, 24.0f / 255.0f, 37.0f / 255.0f, 0.74f);
    D2D1_COLOR_F activeSegment = D2D1::ColorF(137.0f / 255.0f, 180.0f / 255.0f, 250.0f / 255.0f, 0.94f);
    D2D1_COLOR_F center = D2D1::ColorF(17.0f / 255.0f, 17.0f / 255.0f, 27.0f / 255.0f, 0.86f);
    D2D1_COLOR_F text = D2D1::ColorF(205.0f / 255.0f, 214.0f / 255.0f, 244.0f / 255.0f, 0.96f);
    D2D1_COLOR_F activeText = D2D1::ColorF(17.0f / 255.0f, 24.0f / 255.0f, 39.0f / 255.0f, 1.0f);
    D2D1_COLOR_F backdrop = D2D1::ColorF(30.0f / 255.0f, 30.0f / 255.0f, 46.0f / 255.0f, 0.18f);
};

struct NativeSkinMaterial {
    D2D1_COLOR_F tint = D2D1::ColorF(1.0f, 1.0f, 1.0f, 0.9f);
    FLOAT tintOpacity = 0.0f;
    FLOAT grainOpacity = 0.0f;
    D2D1_COLOR_F rim = D2D1::ColorF(1.0f, 1.0f, 1.0f, 0.85f);
    FLOAT rimOpacity = 0.0f;
    FLOAT rimWidth = 1.0f;
    D2D1_COLOR_F highlight = D2D1::ColorF(1.0f, 1.0f, 1.0f, 0.85f);
    FLOAT highlightOpacity = 0.0f;
    D2D1_COLOR_F shadow = D2D1::ColorF(0.0f, 0.0f, 0.0f, 0.85f);
    FLOAT shadowOpacity = 0.0f;
    FLOAT shadowBlur = 28.0f;
    FLOAT shimmerOpacity = 0.0f;
    FLOAT shimmerDurationSeconds = 12.0f;
};

struct NativeSkinPreset {
    std::wstring id;
    std::wstring textureKind = L"noise";
    bool hasImageTexture = false;
    NativeSkinMaterial material;
};

struct NativeSkinLayerProfile {
    bool available = false;
    bool imageTextureSupported = false;
    bool imageTextureFallback = false;
    bool lowCostApproximation = true;
    bool tintEnabled = false;
    bool shadowEnabled = false;
    bool rimEnabled = false;
    bool highlightEnabled = false;
    bool textureLayerEnabled = false;
    int detailLevel = 0;
    std::wstring textureKind = L"noise";
};

struct NativeThemeConfig {
    std::wstring defaultPresetId = L"midnight";
    std::wstring defaultSkinId = L"frosted-glass";
    NativeTheme base;
    std::vector<NativeTheme> presets;
    std::vector<NativeSkinPreset> skinPresets;
};

struct NativeSettings {
    DWORD triggerVk = kDefaultTriggerVk;
    FLOAT wheelScale = 1.0f;
    FLOAT activeSegmentGrowthScale = 1.0f;
    std::wstring performanceMode = L"balanced";
    double inputSensitivity = kDefaultInputSensitivity;
    double inputDeadzone = kDeadzone;
    double inputSettleRadius = kSettleRadius;
    double inputMaxRadius = kMaxRadius;
    double inputTurnDamping = kDefaultTurnDamping;
    double inputCrossDamping = kDefaultCrossDamping;
    DWORD inputTickMs = kDefaultInputTickMs;
    DWORD inputDecayDelayMs = kDefaultDecayDelayMs;
    double inputDecayFactor = kDefaultDecayFactor;
};

struct RenderProbeResult {
    bool ok = false;
    bool d3d11 = false;
    bool usedWarp = false;
    bool dxgi = false;
    bool direct2d = false;
    bool directWrite = false;
    bool directComposition = false;
    bool compositionTarget = false;
    bool compositionSurface = false;
    bool draw = false;
    HRESULT hr = S_OK;
    std::wstring stage = L"not-run";
};

struct RuntimeSmokeResult {
    bool ok = false;
    bool windows = false;
    bool rawInput = false;
    bool renderResources = false;
    bool renderFrame = false;
    int overlayWidth = 0;
    int overlayHeight = 0;
    HRESULT hr = S_OK;
    std::wstring stage = L"not-run";
};

struct PlacementReport {
    bool ok = false;
    POINT cursor = {};
    bool cursorAvailable = false;
    DWORD cursorWin32Error = ERROR_SUCCESS;
    std::wstring monitorSource = L"unknown";
    RECT monitor = {};
    RECT overlay = {};
    POINT overlayCenter = {};
    bool centerWithinMonitor = false;
};

struct ActiveMonitorSelection {
    HMONITOR monitor = nullptr;
    POINT cursor = {};
    bool cursorAvailable = false;
    DWORD cursorWin32Error = ERROR_SUCCESS;
    std::wstring source = L"unknown";
};

struct DpiAwarenessReport {
    bool ok = false;
    std::wstring mode = L"not-set";
    HRESULT hr = S_OK;
};

struct HookProbeResult {
    bool ok = false;
    bool keyboard = false;
    bool mouse = false;
    HRESULT hr = S_OK;
    std::wstring stage = L"not-run";
};

struct InputSimulationReport {
    bool ok = false;
    int segmentCount = 0;
    int expectedSegments = 0;
    int visitedSegments = 0;
    bool deadzoneKeepsCenter = false;
    bool maxRadiusReachable = false;
    double sampleRadius = 0.0;
    std::vector<int> visited;
};

struct UnsupportedActionReport {
    std::wstring wheel;
    std::wstring segment;
    std::wstring action;
    std::wstring type;
    std::wstring reason;
};

struct ActionCompatibilityResult {
    bool ok = true;
    int total = 0;
    int supported = 0;
    int unsupported = 0;
    std::vector<std::wstring> supportedTypes;
    std::vector<std::wstring> unsupportedTypes;
    std::vector<UnsupportedActionReport> unsupportedActions;
};

struct ClipboardFormatData {
    UINT format = 0;
    std::vector<BYTE> bytes;
};

struct ClipboardSnapshot {
    std::vector<ClipboardFormatData> formats;
};

struct CursorLockReport {
    bool requested = false;
    bool originalClipAvailable = false;
    DWORD originalClipWin32Error = ERROR_SUCCESS;
    bool originalCursorAvailable = false;
    DWORD originalCursorWin32Error = ERROR_SUCCESS;
    POINT originalCursor = {};
    POINT lockPoint = {};
    bool setCenterOk = false;
    DWORD setCenterWin32Error = ERROR_SUCCESS;
    bool clipLockOk = false;
    DWORD clipLockWin32Error = ERROR_SUCCESS;
    bool blankCursorSet = false;
    int hideCursorCalls = 0;
    bool unlockCalled = false;
    bool restoreClipOk = false;
    DWORD restoreClipWin32Error = ERROR_SUCCESS;
    bool restorePositionOk = false;
    DWORD restorePositionWin32Error = ERROR_SUCCESS;
    bool cursorAfterRestoreAvailable = false;
    DWORD cursorAfterRestoreWin32Error = ERROR_SUCCESS;
    POINT cursorAfterRestore = {};
    bool cursorRestored = false;
    int showCursorCalls = 0;
};

enum class JsonType {
    Null,
    Bool,
    Number,
    String,
    Array,
    Object,
};

struct JsonValue {
    JsonType type = JsonType::Null;
    bool boolValue = false;
    double numberValue = 0.0;
    std::string stringValue;
    std::vector<JsonValue> arrayValue;
    std::map<std::string, JsonValue> objectValue;

    const JsonValue* Get(const std::string& key) const {
        if (type != JsonType::Object) return nullptr;
        auto it = objectValue.find(key);
        return it == objectValue.end() ? nullptr : &it->second;
    }
};

class JsonParser {
public:
    explicit JsonParser(std::string text) : text_(std::move(text)) {}

    std::optional<JsonValue> Parse() {
        SkipWhitespace();
        auto value = ParseValue();
        if (!value) return std::nullopt;
        SkipWhitespace();
        return pos_ == text_.size() ? value : std::nullopt;
    }

private:
    static bool IsHex(char c) {
        return (c >= '0' && c <= '9') ||
            (c >= 'a' && c <= 'f') ||
            (c >= 'A' && c <= 'F');
    }

    static int HexValue(char c) {
        if (c >= '0' && c <= '9') return c - '0';
        if (c >= 'a' && c <= 'f') return 10 + c - 'a';
        if (c >= 'A' && c <= 'F') return 10 + c - 'A';
        return 0;
    }

    static void AppendUtf8(std::string& out, uint32_t cp) {
        if (cp <= 0x7f) {
            out.push_back(static_cast<char>(cp));
        } else if (cp <= 0x7ff) {
            out.push_back(static_cast<char>(0xc0 | (cp >> 6)));
            out.push_back(static_cast<char>(0x80 | (cp & 0x3f)));
        } else if (cp <= 0xffff) {
            out.push_back(static_cast<char>(0xe0 | (cp >> 12)));
            out.push_back(static_cast<char>(0x80 | ((cp >> 6) & 0x3f)));
            out.push_back(static_cast<char>(0x80 | (cp & 0x3f)));
        } else {
            out.push_back(static_cast<char>(0xf0 | (cp >> 18)));
            out.push_back(static_cast<char>(0x80 | ((cp >> 12) & 0x3f)));
            out.push_back(static_cast<char>(0x80 | ((cp >> 6) & 0x3f)));
            out.push_back(static_cast<char>(0x80 | (cp & 0x3f)));
        }
    }

    void SkipWhitespace() {
        while (pos_ < text_.size()) {
            char c = text_[pos_];
            if (c != ' ' && c != '\n' && c != '\r' && c != '\t') break;
            ++pos_;
        }
    }

    bool Consume(char expected) {
        SkipWhitespace();
        if (pos_ >= text_.size() || text_[pos_] != expected) return false;
        ++pos_;
        return true;
    }

    bool MatchLiteral(const char* literal) {
        size_t len = std::strlen(literal);
        if (text_.compare(pos_, len, literal) != 0) return false;
        pos_ += len;
        return true;
    }

    std::optional<uint32_t> ParseHex4() {
        if (pos_ + 4 > text_.size()) return std::nullopt;
        uint32_t value = 0;
        for (int i = 0; i < 4; ++i) {
            char c = text_[pos_ + i];
            if (!IsHex(c)) return std::nullopt;
            value = (value << 4) | static_cast<uint32_t>(HexValue(c));
        }
        pos_ += 4;
        return value;
    }

    std::optional<JsonValue> ParseString() {
        if (!Consume('"')) return std::nullopt;
        std::string out;
        while (pos_ < text_.size()) {
            unsigned char c = static_cast<unsigned char>(text_[pos_++]);
            if (c == '"') {
                JsonValue value;
                value.type = JsonType::String;
                value.stringValue = std::move(out);
                return value;
            }
            if (c != '\\') {
                out.push_back(static_cast<char>(c));
                continue;
            }
            if (pos_ >= text_.size()) return std::nullopt;
            char esc = text_[pos_++];
            switch (esc) {
            case '"': out.push_back('"'); break;
            case '\\': out.push_back('\\'); break;
            case '/': out.push_back('/'); break;
            case 'b': out.push_back('\b'); break;
            case 'f': out.push_back('\f'); break;
            case 'n': out.push_back('\n'); break;
            case 'r': out.push_back('\r'); break;
            case 't': out.push_back('\t'); break;
            case 'u': {
                auto first = ParseHex4();
                if (!first) return std::nullopt;
                uint32_t cp = *first;
                if (cp >= 0xd800 && cp <= 0xdbff) {
                    if (pos_ + 6 > text_.size() || text_[pos_] != '\\' || text_[pos_ + 1] != 'u') {
                        return std::nullopt;
                    }
                    pos_ += 2;
                    auto second = ParseHex4();
                    if (!second || *second < 0xdc00 || *second > 0xdfff) return std::nullopt;
                    cp = 0x10000 + ((cp - 0xd800) << 10) + (*second - 0xdc00);
                }
                AppendUtf8(out, cp);
                break;
            }
            default:
                return std::nullopt;
            }
        }
        return std::nullopt;
    }

    std::optional<JsonValue> ParseNumber() {
        size_t start = pos_;
        if (pos_ < text_.size() && text_[pos_] == '-') ++pos_;
        while (pos_ < text_.size() && std::isdigit(static_cast<unsigned char>(text_[pos_]))) ++pos_;
        if (pos_ < text_.size() && text_[pos_] == '.') {
            ++pos_;
            while (pos_ < text_.size() && std::isdigit(static_cast<unsigned char>(text_[pos_]))) ++pos_;
        }
        if (pos_ < text_.size() && (text_[pos_] == 'e' || text_[pos_] == 'E')) {
            ++pos_;
            if (pos_ < text_.size() && (text_[pos_] == '+' || text_[pos_] == '-')) ++pos_;
            while (pos_ < text_.size() && std::isdigit(static_cast<unsigned char>(text_[pos_]))) ++pos_;
        }
        if (start == pos_) return std::nullopt;

        JsonValue value;
        value.type = JsonType::Number;
        value.numberValue = std::strtod(text_.c_str() + start, nullptr);
        return value;
    }

    std::optional<JsonValue> ParseArray() {
        if (!Consume('[')) return std::nullopt;
        JsonValue value;
        value.type = JsonType::Array;
        SkipWhitespace();
        if (Consume(']')) return value;
        while (true) {
            auto item = ParseValue();
            if (!item) return std::nullopt;
            value.arrayValue.push_back(std::move(*item));
            SkipWhitespace();
            if (Consume(']')) return value;
            if (!Consume(',')) return std::nullopt;
        }
    }

    std::optional<JsonValue> ParseObject() {
        if (!Consume('{')) return std::nullopt;
        JsonValue value;
        value.type = JsonType::Object;
        SkipWhitespace();
        if (Consume('}')) return value;
        while (true) {
            auto key = ParseString();
            if (!key || key->type != JsonType::String) return std::nullopt;
            if (!Consume(':')) return std::nullopt;
            auto item = ParseValue();
            if (!item) return std::nullopt;
            value.objectValue.emplace(std::move(key->stringValue), std::move(*item));
            SkipWhitespace();
            if (Consume('}')) return value;
            if (!Consume(',')) return std::nullopt;
        }
    }

    std::optional<JsonValue> ParseValue() {
        SkipWhitespace();
        if (pos_ >= text_.size()) return std::nullopt;
        char c = text_[pos_];
        if (c == '"') return ParseString();
        if (c == '{') return ParseObject();
        if (c == '[') return ParseArray();
        if (c == '-' || (c >= '0' && c <= '9')) return ParseNumber();
        if (MatchLiteral("true")) {
            JsonValue value;
            value.type = JsonType::Bool;
            value.boolValue = true;
            return value;
        }
        if (MatchLiteral("false")) {
            JsonValue value;
            value.type = JsonType::Bool;
            value.boolValue = false;
            return value;
        }
        if (MatchLiteral("null")) {
            JsonValue value;
            return value;
        }
        return std::nullopt;
    }

    std::string text_;
    size_t pos_ = 0;
};

HINSTANCE g_instance = nullptr;
HWND g_messageWindow = nullptr;
HWND g_overlayWindow = nullptr;
HHOOK g_keyboardHook = nullptr;
HHOOK g_mouseHook = nullptr;
NOTIFYICONDATAW g_tray = {};
AppConfig g_config;
NativeThemeConfig g_themeConfig;
NativeSettings g_settings;
int g_currentWheel = 0;
int g_selectedSegment = -1;
std::vector<int> g_itemSelection;
std::vector<FLOAT> g_segmentActivation;
Action g_dynamicClipboardAction;
bool g_inJoystickMode = false;
bool g_triggerWasDown = false;
double g_inputX = 0.0;
double g_inputY = 0.0;
DWORD g_lastInputTick = 0;
RECT g_originalClipRect = {};
RECT g_overlayBounds = {};
HCURSOR g_blankCursor = nullptr;
HANDLE g_instanceMutex = nullptr;
HANDLE g_shutdownEvent = nullptr;
POINT g_originalCursorPos = {};
bool g_cursorLocked = false;
bool g_originalClipCaptured = false;
bool g_originalCursorCaptured = false;
CursorLockReport g_cursorLockReport;
DWORD g_ignoreRawInputUntil = 0;
bool g_overlayDirty = false;
DWORD g_lastAnimationTick = 0;
ComPtr<ID3D11Device> g_d3dDevice;
ComPtr<IDXGIDevice> g_dxgiDevice;
ComPtr<ID2D1Factory1> g_d2dFactory;
ComPtr<ID2D1Device> g_d2dDevice;
ComPtr<ID2D1DeviceContext> g_d2dContext;
ComPtr<IDWriteFactory> g_dwriteFactory;
ComPtr<IDWriteTextFormat> g_iconTextFormat;
ComPtr<IDWriteTextFormat> g_shortTextFormat;
ComPtr<IDWriteTextFormat> g_titleTextFormat;
ComPtr<IDWriteTextFormat> g_bodyTextFormat;
ComPtr<IDCompositionDevice> g_dcompDevice;
ComPtr<IDCompositionTarget> g_dcompTarget;
ComPtr<IDCompositionVisual> g_dcompVisual;
ComPtr<IDCompositionSurface> g_dcompSurface;
int g_overlayPixelWidth = 0;
int g_overlayPixelHeight = 0;
DpiAwarenessReport g_dpiAwareness;

std::wstring Utf8ToWide(const std::string& input) {
    if (input.empty()) return {};
    int len = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, input.data(), static_cast<int>(input.size()), nullptr, 0);
    if (len <= 0) {
        len = MultiByteToWideChar(CP_UTF8, 0, input.data(), static_cast<int>(input.size()), nullptr, 0);
    }
    if (len <= 0) return {};
    std::wstring output(static_cast<size_t>(len), L'\0');
    MultiByteToWideChar(CP_UTF8, 0, input.data(), static_cast<int>(input.size()), output.data(), len);
    return output;
}

std::string WideToUtf8(const std::wstring& input) {
    if (input.empty()) return {};
    int len = WideCharToMultiByte(CP_UTF8, 0, input.data(), static_cast<int>(input.size()), nullptr, 0, nullptr, nullptr);
    if (len <= 0) return {};
    std::string output(static_cast<size_t>(len), '\0');
    WideCharToMultiByte(CP_UTF8, 0, input.data(), static_cast<int>(input.size()), output.data(), len, nullptr, nullptr);
    return output;
}

std::string ReadFileBytes(const std::filesystem::path& path) {
    std::ifstream file(path, std::ios::binary);
    if (!file) return {};
    std::ostringstream stream;
    stream << file.rdbuf();
    return stream.str();
}

bool WriteFileBytes(const std::filesystem::path& path, const std::string& text) {
    std::ofstream file(path, std::ios::binary | std::ios::trunc);
    if (!file) return false;
    file.write(text.data(), static_cast<std::streamsize>(text.size()));
    return file.good();
}

std::filesystem::path ExeDirectory() {
    wchar_t buffer[MAX_PATH] = {};
    GetModuleFileNameW(nullptr, buffer, MAX_PATH);
    std::filesystem::path path(buffer);
    return path.parent_path();
}

std::filesystem::path ExePath() {
    std::wstring buffer(MAX_PATH, L'\0');
    DWORD length = GetModuleFileNameW(nullptr, buffer.data(), static_cast<DWORD>(buffer.size()));
    while (length == buffer.size()) {
        buffer.resize(buffer.size() * 2);
        length = GetModuleFileNameW(nullptr, buffer.data(), static_cast<DWORD>(buffer.size()));
    }
    if (length == 0) return {};
    buffer.resize(length);
    return std::filesystem::path(buffer);
}

std::wstring LowercasePathText(const std::filesystem::path& path) {
    std::wstring text = path.wstring();
    std::transform(text.begin(), text.end(), text.begin(), [](wchar_t ch) {
        return static_cast<wchar_t>(std::towlower(ch));
    });
    return text;
}

std::uint64_t Fnv1a64(const std::wstring& text) {
    std::uint64_t hash = 14695981039346656037ull;
    for (wchar_t ch : text) {
        std::uint32_t value = static_cast<std::uint32_t>(ch);
        hash ^= value & 0xffu;
        hash *= 1099511628211ull;
        hash ^= (value >> 8u) & 0xffu;
        hash *= 1099511628211ull;
    }
    return hash;
}

std::wstring ShutdownEventNameForPath(const std::filesystem::path& path) {
    std::uint64_t hash = Fnv1a64(LowercasePathText(path));
    wchar_t buffer[32] = {};
    swprintf_s(buffer, L"%016llX", static_cast<unsigned long long>(hash));
    return std::wstring(kShutdownEventPrefix) + buffer;
}

std::optional<std::filesystem::path> EnvironmentDirectory(const wchar_t* name) {
    DWORD required = GetEnvironmentVariableW(name, nullptr, 0);
    if (required == 0) return std::nullopt;

    std::wstring value(required, L'\0');
    DWORD written = GetEnvironmentVariableW(name, value.data(), required);
    if (written == 0 || written >= required) return std::nullopt;
    value.resize(written);
    if (value.empty()) return std::nullopt;

    std::filesystem::path path(value);
    std::error_code ec;
    if (!std::filesystem::exists(path, ec) || ec) return std::nullopt;
    return path;
}

std::optional<std::filesystem::path> FindFilePath(const wchar_t* fileName) {
    std::vector<std::filesystem::path> seeds;
    if (auto configDir = EnvironmentDirectory(L"RADIAL_CONFIG_DIR")) {
        seeds.push_back(*configDir);
    }
    seeds.push_back(ExeDirectory());
    seeds.push_back(std::filesystem::current_path());

    for (const auto& seed : seeds) {
        std::filesystem::path current = seed;
        for (int depth = 0; depth < 6; ++depth) {
            const std::filesystem::path candidate = current / fileName;
            std::error_code ec;
            if (std::filesystem::exists(candidate, ec) && !ec) return candidate;
            if (!current.has_parent_path()) break;
            current = current.parent_path();
        }
    }
    {
        std::vector<std::filesystem::path> candidates = {
            ExeDirectory() / fileName,
            std::filesystem::current_path() / fileName,
        };
        for (const auto& candidate : candidates) {
            std::error_code ec;
            if (std::filesystem::exists(candidate, ec) && !ec) return candidate;
        }
    }
    return std::nullopt;
}

std::optional<std::filesystem::path> FindConfigPath() {
    return FindFilePath(L"user-config.json");
}

std::string JsonEscape(const std::wstring& input) {
    std::string utf8 = WideToUtf8(input);
    std::string output;
    output.reserve(utf8.size() + 8);
    for (unsigned char c : utf8) {
        switch (c) {
        case '"': output += "\\\""; break;
        case '\\': output += "\\\\"; break;
        case '\b': output += "\\b"; break;
        case '\f': output += "\\f"; break;
        case '\n': output += "\\n"; break;
        case '\r': output += "\\r"; break;
        case '\t': output += "\\t"; break;
        default:
            if (c < 0x20) {
                char buffer[7] = {};
                sprintf_s(buffer, "\\u%04x", c);
                output += buffer;
            } else {
                output.push_back(static_cast<char>(c));
            }
            break;
        }
    }
    return output;
}

std::string JsonStringValue(const std::filesystem::path& path) {
    return "\"" + JsonEscape(path.wstring()) + "\"";
}

std::string JsonStringValue(const std::wstring& value) {
    return "\"" + JsonEscape(value) + "\"";
}

std::string JsonUtf8StringValue(const std::string& value) {
    return JsonStringValue(Utf8ToWide(value));
}

std::string JsonNullablePath(const std::optional<std::filesystem::path>& path) {
    return path ? JsonStringValue(*path) : "null";
}

std::string JsonStringArray(const std::vector<std::wstring>& values) {
    std::ostringstream json;
    json << "[";
    for (size_t i = 0; i < values.size(); ++i) {
        if (i > 0) json << ", ";
        json << JsonStringValue(values[i]);
    }
    json << "]";
    return json.str();
}

std::string JsonWordArray(const std::vector<WORD>& values) {
    std::ostringstream json;
    json << "[";
    for (size_t i = 0; i < values.size(); ++i) {
        if (i > 0) json << ", ";
        json << static_cast<unsigned int>(values[i]);
    }
    json << "]";
    return json.str();
}

std::string JsonIntArray(const std::vector<int>& values) {
    std::ostringstream json;
    json << "[";
    for (size_t i = 0; i < values.size(); ++i) {
        if (i > 0) json << ", ";
        json << values[i];
    }
    json << "]";
    return json.str();
}

std::string JsonUnsupportedActions(const std::vector<UnsupportedActionReport>& actions) {
    std::ostringstream json;
    json << "[";
    for (size_t i = 0; i < actions.size(); ++i) {
        const UnsupportedActionReport& action = actions[i];
        if (i > 0) json << ", ";
        json << "{ "
            << "\"wheel\": " << JsonStringValue(action.wheel) << ", "
            << "\"segment\": " << JsonStringValue(action.segment) << ", "
            << "\"action\": " << JsonStringValue(action.action) << ", "
            << "\"type\": " << JsonStringValue(action.type) << ", "
            << "\"reason\": " << JsonStringValue(action.reason)
            << " }";
    }
    json << "]";
    return json.str();
}

std::string JsonPoint(const POINT& point) {
    std::ostringstream json;
    json << "{ \"x\": " << point.x << ", \"y\": " << point.y << " }";
    return json.str();
}

std::string JsonRect(const RECT& rect) {
    std::ostringstream json;
    json << "{ \"left\": " << rect.left
        << ", \"top\": " << rect.top
        << ", \"right\": " << rect.right
        << ", \"bottom\": " << rect.bottom
        << ", \"width\": " << (rect.right - rect.left)
        << ", \"height\": " << (rect.bottom - rect.top)
        << " }";
    return json.str();
}

std::string JsonBool(bool value) {
    return value ? "true" : "false";
}

std::string JsonCursorLockReport(const CursorLockReport& report) {
    std::ostringstream json;
    json << "{\n";
    json << "  \"requested\": " << JsonBool(report.requested) << ",\n";
    json << "  \"originalClipAvailable\": " << JsonBool(report.originalClipAvailable) << ",\n";
    json << "  \"originalClipWin32Error\": " << report.originalClipWin32Error << ",\n";
    json << "  \"originalCursorAvailable\": " << JsonBool(report.originalCursorAvailable) << ",\n";
    json << "  \"originalCursorWin32Error\": " << report.originalCursorWin32Error << ",\n";
    json << "  \"originalCursor\": " << JsonPoint(report.originalCursor) << ",\n";
    json << "  \"lockPoint\": " << JsonPoint(report.lockPoint) << ",\n";
    json << "  \"setCenterOk\": " << JsonBool(report.setCenterOk) << ",\n";
    json << "  \"setCenterWin32Error\": " << report.setCenterWin32Error << ",\n";
    json << "  \"clipLockOk\": " << JsonBool(report.clipLockOk) << ",\n";
    json << "  \"clipLockWin32Error\": " << report.clipLockWin32Error << ",\n";
    json << "  \"blankCursorSet\": " << JsonBool(report.blankCursorSet) << ",\n";
    json << "  \"hideCursorCalls\": " << report.hideCursorCalls << ",\n";
    json << "  \"unlockCalled\": " << JsonBool(report.unlockCalled) << ",\n";
    json << "  \"restoreClipOk\": " << JsonBool(report.restoreClipOk) << ",\n";
    json << "  \"restoreClipWin32Error\": " << report.restoreClipWin32Error << ",\n";
    json << "  \"restorePositionOk\": " << JsonBool(report.restorePositionOk) << ",\n";
    json << "  \"restorePositionWin32Error\": " << report.restorePositionWin32Error << ",\n";
    json << "  \"cursorAfterRestoreAvailable\": " << JsonBool(report.cursorAfterRestoreAvailable) << ",\n";
    json << "  \"cursorAfterRestoreWin32Error\": " << report.cursorAfterRestoreWin32Error << ",\n";
    json << "  \"cursorAfterRestore\": " << JsonPoint(report.cursorAfterRestore) << ",\n";
    json << "  \"cursorRestored\": " << JsonBool(report.cursorRestored) << ",\n";
    json << "  \"showCursorCalls\": " << report.showCursorCalls << "\n";
    json << "}\n";
    return json.str();
}

DpiAwarenessReport ConfigureDpiAwareness() {
    DpiAwarenessReport report;

    HMODULE user32 = GetModuleHandleW(L"user32.dll");
    using SetProcessDpiAwarenessContextFn = BOOL(WINAPI*)(DPI_AWARENESS_CONTEXT);
    auto setProcessDpiAwarenessContext = user32
        ? reinterpret_cast<SetProcessDpiAwarenessContextFn>(GetProcAddress(user32, "SetProcessDpiAwarenessContext"))
        : nullptr;

    if (setProcessDpiAwarenessContext) {
        if (setProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)) {
            report.ok = true;
            report.mode = L"per-monitor-v2";
            return report;
        }
        report.hr = HRESULT_FROM_WIN32(GetLastError());

        if (setProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE)) {
            report.ok = true;
            report.mode = L"per-monitor";
            report.hr = S_OK;
            return report;
        }
        report.hr = HRESULT_FROM_WIN32(GetLastError());
    }

    if (SetProcessDPIAware()) {
        report.ok = true;
        report.mode = L"system";
        report.hr = S_OK;
        return report;
    }

    report.ok = false;
    report.mode = L"failed";
    report.hr = HRESULT_FROM_WIN32(GetLastError());
    return report;
}

std::wstring HResultHex(HRESULT hr) {
    wchar_t buffer[16] = {};
    swprintf_s(buffer, L"0x%08X", static_cast<unsigned int>(hr));
    return buffer;
}

std::vector<int> SelectionForCurrentWheel(const AppConfig& config) {
    const Wheel* wheel = config.wheels.empty() ? nullptr : &config.wheels.front();
    return std::vector<int>(wheel ? wheel->segments.size() : 0, 0);
}

void ResetSelectionForConfig(const AppConfig& config) {
    g_itemSelection = SelectionForCurrentWheel(config);
    g_selectedSegment = -1;
}

void EnsureSelectionArray() {
    if (g_config.wheels.empty()) {
        g_itemSelection.clear();
        return;
    }
    if (g_currentWheel < 0 || g_currentWheel >= static_cast<int>(g_config.wheels.size())) {
        g_currentWheel = 0;
    }
    const Wheel& wheel = g_config.wheels[static_cast<size_t>(g_currentWheel)];
    if (g_itemSelection.size() != wheel.segments.size()) {
        g_itemSelection.assign(wheel.segments.size(), 0);
    }
}

void EnsureSegmentActivationArray() {
    if (g_config.wheels.empty()) {
        g_segmentActivation.clear();
        return;
    }
    if (g_currentWheel < 0 || g_currentWheel >= static_cast<int>(g_config.wheels.size())) {
        g_currentWheel = 0;
    }
    const Wheel& wheel = g_config.wheels[static_cast<size_t>(g_currentWheel)];
    if (g_segmentActivation.size() != wheel.segments.size()) {
        g_segmentActivation.assign(wheel.segments.size(), 0.0f);
    }
}

void ResetSegmentActivation() {
    if (g_config.wheels.empty()) {
        g_segmentActivation.clear();
    } else {
        if (g_currentWheel < 0 || g_currentWheel >= static_cast<int>(g_config.wheels.size())) {
            g_currentWheel = 0;
        }
        const Wheel& wheel = g_config.wheels[static_cast<size_t>(g_currentWheel)];
        g_segmentActivation.assign(wheel.segments.size(), 0.0f);
    }
    g_lastAnimationTick = GetTickCount();
}

std::wstring JsonString(const JsonValue& obj, const std::string& key) {
    const JsonValue* value = obj.Get(key);
    if (!value || value->type != JsonType::String) return {};
    return Utf8ToWide(value->stringValue);
}

std::string JsonUtf8String(const JsonValue& obj, const std::string& key) {
    const JsonValue* value = obj.Get(key);
    if (!value || value->type != JsonType::String) return {};
    return value->stringValue;
}

double JsonNumber(const JsonValue& obj, const std::string& key, double fallback) {
    const JsonValue* value = obj.Get(key);
    if (!value || value->type != JsonType::Number) return fallback;
    return value->numberValue;
}

double ClampNumber(double value, double fallback, double minimum, double maximum) {
    if (!std::isfinite(value)) return fallback;
    return std::clamp(value, minimum, maximum);
}

DWORD ClampDword(double value, DWORD fallback, DWORD minimum, DWORD maximum) {
    if (!std::isfinite(value)) return fallback;
    if (value < static_cast<double>(minimum) || value > static_cast<double>(maximum)) return fallback;
    return static_cast<DWORD>(value);
}

FLOAT JsonFloatClamped(const JsonValue& obj, const std::string& key, FLOAT fallback, FLOAT minimum, FLOAT maximum) {
    return static_cast<FLOAT>(ClampNumber(JsonNumber(obj, key, fallback), fallback, minimum, maximum));
}

FLOAT ClampWheelScale(double value) {
    if (!std::isfinite(value)) return 1.0f;
    return std::clamp(static_cast<FLOAT>(value), kWheelScaleMin, kWheelScaleMax);
}

FLOAT ClampActiveGrowthScale(double value) {
    if (!std::isfinite(value)) return 1.0f;
    return std::clamp(static_cast<FLOAT>(value), kActiveGrowthScaleMin, kActiveGrowthScaleMax);
}

int JsonInt(const JsonValue& obj, const std::string& key, int fallback) {
    const JsonValue* value = obj.Get(key);
    if (!value || value->type != JsonType::Number || !std::isfinite(value->numberValue)) return fallback;
    return static_cast<int>(value->numberValue);
}

DWORD JsonVkCode(const JsonValue& obj, const std::string& key, DWORD fallback) {
    const JsonValue* value = obj.Get(key);
    if (!value || value->type != JsonType::Number) return fallback;
    if (value->numberValue < 1.0 || value->numberValue > 255.0) return fallback;
    return static_cast<DWORD>(value->numberValue);
}

std::vector<WORD> JsonShortcut(const JsonValue& obj) {
    std::vector<WORD> keys;
    const JsonValue* value = obj.Get("shortcut");
    if (!value || value->type != JsonType::Array) return keys;
    for (const JsonValue& item : value->arrayValue) {
        if (item.type == JsonType::Number && item.numberValue >= 1 && item.numberValue <= 255) {
            keys.push_back(static_cast<WORD>(item.numberValue));
        }
    }
    return keys;
}

Action ParseAction(const JsonValue& value) {
    Action action;
    action.name = JsonString(value, "name");
    action.icon = JsonString(value, "icon");
    action.type = JsonString(value, "type");
    action.url = JsonString(value, "url");
    action.path = JsonString(value, "path");
    action.processName = JsonString(value, "processName");
    action.text = JsonString(value, "text");
    action.imageDataUrl = JsonUtf8String(value, "imageDataUrl");
    action.shortcut = JsonShortcut(value);
    action.wheelIndex = JsonInt(value, "wheelIndex", -1);
    action.segmentIndex = JsonInt(value, "segmentIndex", -1);
    action.slotIndex = JsonInt(value, "slotIndex", 0);
    action.clipboardSource = JsonString(value, "clipboardSource");
    return action;
}

int HexNibble(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return 10 + c - 'a';
    if (c >= 'A' && c <= 'F') return 10 + c - 'A';
    return 0;
}

int HexByte(char high, char low) {
    return HexNibble(high) * 16 + HexNibble(low);
}

bool StartsWithInsensitive(const std::string& value, const char* prefix) {
    size_t prefixLength = std::strlen(prefix);
    if (value.size() < prefixLength) return false;
    for (size_t i = 0; i < prefixLength; ++i) {
        if (std::tolower(static_cast<unsigned char>(value[i])) != std::tolower(static_cast<unsigned char>(prefix[i]))) {
            return false;
        }
    }
    return true;
}

D2D1_COLOR_F ParseCssColor(const std::string& value, D2D1_COLOR_F fallback) {
    if (value.empty()) return fallback;

    if (value[0] == '#') {
        if (value.size() == 7) {
            return D2D1::ColorF(
                HexByte(value[1], value[2]) / 255.0f,
                HexByte(value[3], value[4]) / 255.0f,
                HexByte(value[5], value[6]) / 255.0f,
                fallback.a > 0.0f ? fallback.a : 1.0f);
        }
        if (value.size() == 4) {
            return D2D1::ColorF(
                (HexNibble(value[1]) * 17) / 255.0f,
                (HexNibble(value[2]) * 17) / 255.0f,
                (HexNibble(value[3]) * 17) / 255.0f,
                fallback.a > 0.0f ? fallback.a : 1.0f);
        }
    }

    if (StartsWithInsensitive(value, "rgba(") || StartsWithInsensitive(value, "rgb(")) {
        size_t open = value.find('(');
        size_t close = value.find(')', open == std::string::npos ? 0 : open);
        if (open == std::string::npos || close == std::string::npos || close <= open + 1) return fallback;

        std::vector<double> parts;
        std::string body = value.substr(open + 1, close - open - 1);
        std::stringstream stream(body);
        std::string token;
        while (std::getline(stream, token, ',')) {
            try {
                parts.push_back(std::stod(token));
            } catch (...) {
                return fallback;
            }
        }
        if (parts.size() >= 3) {
            double alpha = parts.size() >= 4 ? parts[3] : (fallback.a > 0.0f ? fallback.a : 1.0f);
            return D2D1::ColorF(
                static_cast<FLOAT>(std::clamp(parts[0] / 255.0, 0.0, 1.0)),
                static_cast<FLOAT>(std::clamp(parts[1] / 255.0, 0.0, 1.0)),
                static_cast<FLOAT>(std::clamp(parts[2] / 255.0, 0.0, 1.0)),
                static_cast<FLOAT>(std::clamp(alpha, 0.0, 1.0)));
        }
    }

    return fallback;
}

NativeTheme ParseThemePreset(const JsonValue& value, const NativeTheme& base) {
    NativeTheme theme = base;
    theme.id = JsonString(value, "id");
    if (theme.id.empty()) theme.id = base.id;

    if (const JsonValue* colors = value.Get("colors"); colors && colors->type == JsonType::Object) {
        theme.segment = ParseCssColor(JsonUtf8String(*colors, "segmentBackground"), theme.segment);
        theme.activeSegment = ParseCssColor(JsonUtf8String(*colors, "activeSegmentBackground"), theme.activeSegment);
        theme.center = ParseCssColor(JsonUtf8String(*colors, "centerBackground"), theme.center);
        theme.text = ParseCssColor(JsonUtf8String(*colors, "text"), theme.text);
        theme.activeText = ParseCssColor(JsonUtf8String(*colors, "activeText"), theme.activeText);
    }

    if (const JsonValue* backdrop = value.Get("backdrop"); backdrop && backdrop->type == JsonType::Object) {
        D2D1_COLOR_F parsedBackdrop = ParseCssColor(JsonUtf8String(*backdrop, "acrylicColor"), theme.backdrop);
        parsedBackdrop.a = std::min(parsedBackdrop.a, 0.22f);
        theme.backdrop = parsedBackdrop;
    }

    return theme;
}

NativeSkinMaterial ParseSkinMaterial(const JsonValue& value, const NativeSkinMaterial& base) {
    NativeSkinMaterial material = base;
    material.tint = ParseCssColor(JsonUtf8String(value, "tintColor"), material.tint);
    material.tintOpacity = JsonFloatClamped(value, "tintOpacity", material.tintOpacity, 0.0f, 1.0f);
    material.grainOpacity = JsonFloatClamped(value, "grainOpacity", material.grainOpacity, 0.0f, 1.0f);
    material.rim = ParseCssColor(JsonUtf8String(value, "rimColor"), material.rim);
    material.rimOpacity = JsonFloatClamped(value, "rimOpacity", material.rimOpacity, 0.0f, 1.0f);
    material.rimWidth = JsonFloatClamped(value, "rimWidth", material.rimWidth, 0.0f, 8.0f);
    material.highlight = ParseCssColor(JsonUtf8String(value, "highlightColor"), material.highlight);
    material.highlightOpacity = JsonFloatClamped(value, "highlightOpacity", material.highlightOpacity, 0.0f, 1.0f);
    material.shadow = ParseCssColor(JsonUtf8String(value, "shadowColor"), material.shadow);
    material.shadowOpacity = JsonFloatClamped(value, "shadowOpacity", material.shadowOpacity, 0.0f, 1.0f);
    material.shadowBlur = JsonFloatClamped(value, "shadowBlur", material.shadowBlur, 0.0f, 96.0f);
    material.shimmerOpacity = JsonFloatClamped(value, "shimmerOpacity", material.shimmerOpacity, 0.0f, 1.0f);
    material.shimmerDurationSeconds = JsonFloatClamped(value, "shimmerDurationSeconds", material.shimmerDurationSeconds, 4.0f, 30.0f);
    return material;
}

NativeSkinPreset ParseSkinPreset(const JsonValue& value) {
    NativeSkinPreset preset;
    preset.id = JsonString(value, "id");
    preset.textureKind = JsonString(value, "textureKind");
    if (preset.textureKind.empty()) preset.textureKind = L"noise";
    if (const JsonValue* imageTexture = value.Get("imageTexture"); imageTexture && imageTexture->type == JsonType::Object) {
        preset.hasImageTexture = true;
    }
    if (const JsonValue* material = value.Get("material"); material && material->type == JsonType::Object) {
        preset.material = ParseSkinMaterial(*material, preset.material);
    }
    return preset;
}

NativeThemeConfig ParseThemeConfig(const JsonValue& root) {
    NativeThemeConfig config;
    config.defaultPresetId = JsonString(root, "defaultPresetId");
    if (config.defaultPresetId.empty()) config.defaultPresetId = L"midnight";
    config.defaultSkinId = JsonString(root, "defaultSkinId");
    if (config.defaultSkinId.empty()) config.defaultSkinId = L"frosted-glass";

    NativeTheme base;
    base.size = static_cast<FLOAT>(JsonNumber(root, "size", base.size));

    if (const JsonValue* radii = root.Get("radii"); radii && radii->type == JsonType::Object) {
        base.outerRadius = static_cast<FLOAT>(JsonNumber(*radii, "outer", base.outerRadius));
        base.centerRadius = static_cast<FLOAT>(JsonNumber(*radii, "center", base.centerRadius));
    }
    if (const JsonValue* padding = root.Get("padding"); padding && padding->type == JsonType::Object) {
        base.angularPadding = static_cast<FLOAT>(JsonNumber(*padding, "angular", base.angularPadding));
    }
    if (const JsonValue* animation = root.Get("animation"); animation && animation->type == JsonType::Object) {
        base.selectedOuterGrowth = static_cast<FLOAT>(JsonNumber(*animation, "selectedOuterRadiusGrowth", base.selectedOuterGrowth));
        base.selectedInnerGrowth = static_cast<FLOAT>(JsonNumber(*animation, "selectedInnerRadiusGrowth", base.selectedInnerGrowth));
        double durationSeconds = JsonNumber(*animation, "durationSeconds", base.animationDurationMs / 1000.0f);
        if (std::isfinite(durationSeconds)) {
            base.animationDurationMs = std::clamp(static_cast<FLOAT>(durationSeconds * 1000.0), 30.0f, 500.0f);
        }
    }
    if (const JsonValue* colors = root.Get("colors"); colors && colors->type == JsonType::Object) {
        base.segment = ParseCssColor(JsonUtf8String(*colors, "segmentBackground"), base.segment);
        base.activeSegment = ParseCssColor(JsonUtf8String(*colors, "activeSegmentBackground"), base.activeSegment);
        base.center = ParseCssColor(JsonUtf8String(*colors, "centerBackground"), base.center);
        base.text = ParseCssColor(JsonUtf8String(*colors, "text"), base.text);
        base.activeText = ParseCssColor(JsonUtf8String(*colors, "activeText"), base.activeText);
    }
    if (const JsonValue* backdrop = root.Get("backdrop"); backdrop && backdrop->type == JsonType::Object) {
        D2D1_COLOR_F parsedBackdrop = ParseCssColor(JsonUtf8String(*backdrop, "acrylicColor"), base.backdrop);
        parsedBackdrop.a = std::min(parsedBackdrop.a, 0.22f);
        base.backdrop = parsedBackdrop;
    }

    config.base = base;
    if (const JsonValue* presets = root.Get("presets"); presets && presets->type == JsonType::Array) {
        for (const JsonValue& presetValue : presets->arrayValue) {
            if (presetValue.type == JsonType::Object) {
                config.presets.push_back(ParseThemePreset(presetValue, base));
            }
        }
    }
    if (const JsonValue* skinPresets = root.Get("skinPresets"); skinPresets && skinPresets->type == JsonType::Array) {
        for (const JsonValue& presetValue : skinPresets->arrayValue) {
            if (presetValue.type == JsonType::Object) {
                NativeSkinPreset preset = ParseSkinPreset(presetValue);
                if (!preset.id.empty()) {
                    config.skinPresets.push_back(std::move(preset));
                }
            }
        }
    }
    if (!config.skinPresets.empty()) {
        bool hasDefaultSkin = false;
        for (const NativeSkinPreset& preset : config.skinPresets) {
            if (preset.id == config.defaultSkinId) {
                hasDefaultSkin = true;
                break;
            }
        }
        if (!hasDefaultSkin) {
            config.defaultSkinId = config.skinPresets.front().id;
        }
    }
    return config;
}

AppConfig ParseConfig(const JsonValue& root) {
    AppConfig config;
    const JsonValue* wheels = root.Get("wheels");
    if (!wheels || wheels->type != JsonType::Array) return config;

    for (const JsonValue& wheelValue : wheels->arrayValue) {
        if (wheelValue.type != JsonType::Object) continue;
        Wheel wheel;
        wheel.name = JsonString(wheelValue, "name");
        wheel.kind = JsonString(wheelValue, "kind");
        wheel.themeId = JsonString(wheelValue, "themeId");
        wheel.skinId = JsonString(wheelValue, "skinId");
        const JsonValue* segments = wheelValue.Get("segments");
        if (segments && segments->type == JsonType::Array) {
            for (const JsonValue& segmentValue : segments->arrayValue) {
                if (segmentValue.type != JsonType::Object) continue;
                Segment segment;
                segment.label = JsonString(segmentValue, "label");
                const JsonValue* items = segmentValue.Get("items");
                if (items && items->type == JsonType::Array) {
                    for (const JsonValue& itemValue : items->arrayValue) {
                        if (itemValue.type == JsonType::Object) segment.items.push_back(ParseAction(itemValue));
                    }
                }
                wheel.segments.push_back(std::move(segment));
            }
        }
        if (!wheel.segments.empty()) config.wheels.push_back(std::move(wheel));
    }
    return config;
}

AppConfig DefaultConfig() {
    AppConfig config;
    Wheel wheel;
    wheel.name = L"Default";
    wheel.themeId = g_themeConfig.defaultPresetId;
    for (int i = 0; i < 8; ++i) {
        Segment segment;
        segment.label = L"Empty";
        wheel.segments.push_back(std::move(segment));
    }
    config.wheels.push_back(std::move(wheel));
    return config;
}

bool LoadConfig() {
    auto path = FindConfigPath();
    if (!path) {
        g_config = DefaultConfig();
        ResetSelectionForConfig(g_config);
        return false;
    }

    std::string text = ReadFileBytes(*path);
    if (text.size() >= 3 &&
        static_cast<unsigned char>(text[0]) == 0xef &&
        static_cast<unsigned char>(text[1]) == 0xbb &&
        static_cast<unsigned char>(text[2]) == 0xbf) {
        text.erase(0, 3);
    }

    auto parsed = JsonParser(std::move(text)).Parse();
    if (!parsed) {
        g_config = DefaultConfig();
        ResetSelectionForConfig(g_config);
        return false;
    }

    g_config = ParseConfig(*parsed);
    if (g_config.wheels.empty()) {
        g_config = DefaultConfig();
        ResetSelectionForConfig(g_config);
        return false;
    }
    ResetSelectionForConfig(g_config);
    return true;
}

void WriteJsonAction(std::ostringstream& json, const Action& action, int indent) {
    std::string pad(static_cast<size_t>(indent), ' ');
    bool wrote = false;
    auto fieldPrefix = [&]() {
        if (wrote) json << ",\n";
        json << pad;
        wrote = true;
    };

    json << "{\n";
    fieldPrefix(); json << "\"name\": " << JsonStringValue(action.name);
    if (!action.icon.empty()) {
        fieldPrefix(); json << "\"icon\": " << JsonStringValue(action.icon);
    }
    fieldPrefix(); json << "\"type\": " << JsonStringValue(action.type);
    if (!action.url.empty()) {
        fieldPrefix(); json << "\"url\": " << JsonStringValue(action.url);
    }
    if (!action.path.empty()) {
        fieldPrefix(); json << "\"path\": " << JsonStringValue(action.path);
    }
    if (!action.processName.empty()) {
        fieldPrefix(); json << "\"processName\": " << JsonStringValue(action.processName);
    }
    if (!action.shortcut.empty()) {
        fieldPrefix(); json << "\"shortcut\": " << JsonWordArray(action.shortcut);
    }
    if (!action.text.empty()) {
        fieldPrefix(); json << "\"text\": " << JsonStringValue(action.text);
    }
    if (!action.imageDataUrl.empty()) {
        fieldPrefix(); json << "\"imageDataUrl\": " << JsonUtf8StringValue(action.imageDataUrl);
    }
    if (action.wheelIndex >= 0) {
        fieldPrefix(); json << "\"wheelIndex\": " << action.wheelIndex;
    }
    if (action.segmentIndex >= 0) {
        fieldPrefix(); json << "\"segmentIndex\": " << action.segmentIndex;
    }
    if (action.slotIndex > 0) {
        fieldPrefix(); json << "\"slotIndex\": " << action.slotIndex;
    }
    if (!action.clipboardSource.empty()) {
        fieldPrefix(); json << "\"clipboardSource\": " << JsonStringValue(action.clipboardSource);
    }
    json << "\n" << std::string(static_cast<size_t>(indent - 2), ' ') << "}";
}

std::string SerializeConfig(const AppConfig& config) {
    std::ostringstream json;
    json << "{\n  \"wheels\": [\n";
    for (size_t wheelIndex = 0; wheelIndex < config.wheels.size(); ++wheelIndex) {
        const Wheel& wheel = config.wheels[wheelIndex];
        if (wheelIndex > 0) json << ",\n";
        json << "    {\n";
        json << "      \"name\": " << JsonStringValue(wheel.name);
        if (!wheel.kind.empty()) json << ",\n      \"kind\": " << JsonStringValue(wheel.kind);
        if (!wheel.themeId.empty()) json << ",\n      \"themeId\": " << JsonStringValue(wheel.themeId);
        if (!wheel.skinId.empty()) json << ",\n      \"skinId\": " << JsonStringValue(wheel.skinId);
        json << ",\n      \"segments\": [\n";
        for (size_t segmentIndex = 0; segmentIndex < wheel.segments.size(); ++segmentIndex) {
            const Segment& segment = wheel.segments[segmentIndex];
            if (segmentIndex > 0) json << ",\n";
            json << "        { \"label\": " << JsonStringValue(segment.label) << ", \"items\": [";
            if (!segment.items.empty()) {
                json << "\n";
                for (size_t itemIndex = 0; itemIndex < segment.items.size(); ++itemIndex) {
                    if (itemIndex > 0) json << ",\n";
                    json << "          ";
                    WriteJsonAction(json, segment.items[itemIndex], 12);
                }
                json << "\n        ";
            }
            json << "] }";
        }
        json << "\n      ]\n    }";
    }
    json << "\n  ]\n}\n";
    return json.str();
}

bool SaveConfig() {
    auto path = FindConfigPath();
    if (!path) return false;
    return WriteFileBytes(*path, SerializeConfig(g_config));
}

bool LoadThemeConfig() {
    auto path = FindFilePath(L"theme-config.json");
    if (!path) {
        g_themeConfig = NativeThemeConfig{};
        return false;
    }

    std::string text = ReadFileBytes(*path);
    if (text.size() >= 3 &&
        static_cast<unsigned char>(text[0]) == 0xef &&
        static_cast<unsigned char>(text[1]) == 0xbb &&
        static_cast<unsigned char>(text[2]) == 0xbf) {
        text.erase(0, 3);
    }

    auto parsed = JsonParser(std::move(text)).Parse();
    if (!parsed) {
        g_themeConfig = NativeThemeConfig{};
        return false;
    }

    g_themeConfig = ParseThemeConfig(*parsed);
    return true;
}

std::wstring NormalizePerformanceMode(std::wstring value) {
    if (value == L"quality" || value == L"balanced" || value == L"performance") return value;
    return L"balanced";
}

void ApplyInputProfileDefaults(NativeSettings& settings) {
    if (settings.performanceMode == L"quality") {
        settings.inputSensitivity = 1.12;
        settings.inputDeadzone = 46.0;
        settings.inputSettleRadius = 70.0;
        settings.inputMaxRadius = 165.0;
        settings.inputTurnDamping = 0.66;
        settings.inputCrossDamping = 0.88;
        settings.inputTickMs = 16;
        settings.inputDecayDelayMs = 240;
        settings.inputDecayFactor = 0.95;
        return;
    }

    if (settings.performanceMode == L"performance") {
        settings.inputSensitivity = 1.45;
        settings.inputDeadzone = 36.0;
        settings.inputSettleRadius = 54.0;
        settings.inputMaxRadius = 150.0;
        settings.inputTurnDamping = 0.48;
        settings.inputCrossDamping = 0.72;
        settings.inputTickMs = 20;
        settings.inputDecayDelayMs = 140;
        settings.inputDecayFactor = 0.90;
        return;
    }

    settings.inputSensitivity = kDefaultInputSensitivity;
    settings.inputDeadzone = 40.0;
    settings.inputSettleRadius = 60.0;
    settings.inputMaxRadius = 155.0;
    settings.inputTurnDamping = kDefaultTurnDamping;
    settings.inputCrossDamping = kDefaultCrossDamping;
    settings.inputTickMs = kDefaultInputTickMs;
    settings.inputDecayDelayMs = kDefaultDecayDelayMs;
    settings.inputDecayFactor = kDefaultDecayFactor;
}

void ApplyInputProfileOverrides(NativeSettings& settings, const JsonValue& native) {
    settings.inputSensitivity = ClampNumber(
        JsonNumber(native, "inputSensitivity", settings.inputSensitivity),
        settings.inputSensitivity,
        0.5,
        3.0);
    settings.inputDeadzone = ClampNumber(
        JsonNumber(native, "deadzone", settings.inputDeadzone),
        settings.inputDeadzone,
        10.0,
        120.0);
    settings.inputMaxRadius = ClampNumber(
        JsonNumber(native, "maxRadius", settings.inputMaxRadius),
        settings.inputMaxRadius,
        80.0,
        260.0);
    settings.inputSettleRadius = ClampNumber(
        JsonNumber(native, "settleRadius", settings.inputSettleRadius),
        settings.inputSettleRadius,
        settings.inputDeadzone,
        settings.inputMaxRadius);
    settings.inputTurnDamping = ClampNumber(
        JsonNumber(native, "turnDamping", settings.inputTurnDamping),
        settings.inputTurnDamping,
        0.1,
        0.95);
    settings.inputCrossDamping = ClampNumber(
        JsonNumber(native, "crossDamping", settings.inputCrossDamping),
        settings.inputCrossDamping,
        0.2,
        0.98);
    settings.inputTickMs = ClampDword(
        JsonNumber(native, "tickMs", settings.inputTickMs),
        settings.inputTickMs,
        8,
        33);
    settings.inputDecayDelayMs = ClampDword(
        JsonNumber(native, "decayDelayMs", settings.inputDecayDelayMs),
        settings.inputDecayDelayMs,
        50,
        600);
    settings.inputDecayFactor = ClampNumber(
        JsonNumber(native, "decayFactor", settings.inputDecayFactor),
        settings.inputDecayFactor,
        0.75,
        0.99);

    if (settings.inputMaxRadius <= settings.inputDeadzone) {
        settings.inputMaxRadius = std::min(260.0, settings.inputDeadzone + 40.0);
    }
    settings.inputSettleRadius = std::clamp(settings.inputSettleRadius, settings.inputDeadzone, settings.inputMaxRadius);
}

NativeSettings ParseAppSettings(const JsonValue& root) {
    NativeSettings settings;
    settings.wheelScale = ClampWheelScale(JsonNumber(root, "wheelScale", settings.wheelScale));
    settings.activeSegmentGrowthScale = ClampActiveGrowthScale(JsonNumber(root, "activeSegmentGrowthScale", settings.activeSegmentGrowthScale));
    settings.performanceMode = NormalizePerformanceMode(JsonString(root, "performanceMode"));
    settings.triggerVk = JsonVkCode(root, "nativeTriggerVk", settings.triggerVk);
    settings.triggerVk = JsonVkCode(root, "hotkeyVkCode", settings.triggerVk);
    ApplyInputProfileDefaults(settings);

    if (const JsonValue* native = root.Get("native"); native && native->type == JsonType::Object) {
        settings.wheelScale = ClampWheelScale(JsonNumber(*native, "wheelScale", settings.wheelScale));
        settings.activeSegmentGrowthScale = ClampActiveGrowthScale(JsonNumber(*native, "activeSegmentGrowthScale", settings.activeSegmentGrowthScale));
        std::wstring mode = JsonString(*native, "performanceMode");
        if (!mode.empty()) {
            settings.performanceMode = NormalizePerformanceMode(mode);
            ApplyInputProfileDefaults(settings);
        }
        settings.triggerVk = JsonVkCode(*native, "triggerVk", settings.triggerVk);
        ApplyInputProfileOverrides(settings, *native);
    }

    return settings;
}

bool LoadAppSettings() {
    auto path = FindFilePath(L"app-settings.json");
    if (!path) {
        g_settings = NativeSettings{};
        return false;
    }

    std::string text = ReadFileBytes(*path);
    if (text.size() >= 3 &&
        static_cast<unsigned char>(text[0]) == 0xef &&
        static_cast<unsigned char>(text[1]) == 0xbb &&
        static_cast<unsigned char>(text[2]) == 0xbf) {
        text.erase(0, 3);
    }

    auto parsed = JsonParser(std::move(text)).Parse();
    if (!parsed) {
        g_settings = NativeSettings{};
        return false;
    }

    g_settings = ParseAppSettings(*parsed);
    return true;
}

Wheel* CurrentWheel() {
    if (g_config.wheels.empty()) return nullptr;
    if (g_currentWheel < 0 || g_currentWheel >= static_cast<int>(g_config.wheels.size())) g_currentWheel = 0;
    EnsureSelectionArray();
    return &g_config.wheels[static_cast<size_t>(g_currentWheel)];
}

bool IsClipboardWheel(const Wheel& wheel) {
    return wheel.kind == L"clipboard";
}

int ItemCountForSegment(const Wheel& wheel, const Segment& segment) {
    if (IsClipboardWheel(wheel)) return 2;
    return static_cast<int>(segment.items.size());
}

Action* BuildClipboardDynamicAction(const Segment& segment, int segmentIndex, int itemIndex) {
    g_dynamicClipboardAction = Action{};
    g_dynamicClipboardAction.wheelIndex = g_currentWheel;
    g_dynamicClipboardAction.segmentIndex = segmentIndex;
    g_dynamicClipboardAction.slotIndex = 0;

    if (segment.items.empty()) {
        if (itemIndex == 1) {
            g_dynamicClipboardAction.name = L"Save clipboard";
            g_dynamicClipboardAction.icon = L"Clip";
            g_dynamicClipboardAction.type = L"CLIPBOARD_SAVE_CLIPBOARD";
            g_dynamicClipboardAction.clipboardSource = L"clipboard";
        } else {
            g_dynamicClipboardAction.name = L"Save selection";
            g_dynamicClipboardAction.icon = L"Sel";
            g_dynamicClipboardAction.type = L"CLIPBOARD_SAVE_SELECTION";
            g_dynamicClipboardAction.clipboardSource = L"selection";
        }
        return &g_dynamicClipboardAction;
    }

    if (itemIndex == 1) {
        g_dynamicClipboardAction.name = L"Clear slot";
        g_dynamicClipboardAction.icon = L"Clr";
        g_dynamicClipboardAction.type = L"CLIPBOARD_CLEAR_SLOT";
        return &g_dynamicClipboardAction;
    }

    return const_cast<Action*>(&segment.items.front());
}

Action* ResolveActionForSegment(Wheel& wheel, int segmentIndex) {
    if (segmentIndex < 0 || segmentIndex >= static_cast<int>(wheel.segments.size())) return nullptr;
    Segment& segment = wheel.segments[static_cast<size_t>(segmentIndex)];
    int itemCount = ItemCountForSegment(wheel, segment);
    if (itemCount <= 0) return nullptr;
    if (g_itemSelection.size() != wheel.segments.size()) g_itemSelection.assign(wheel.segments.size(), 0);
    int& index = g_itemSelection[static_cast<size_t>(segmentIndex)];
    if (index < 0 || index >= itemCount) index = 0;
    if (IsClipboardWheel(wheel)) return BuildClipboardDynamicAction(segment, segmentIndex, index);
    if (segment.items.empty()) return nullptr;
    return &segment.items[static_cast<size_t>(index)];
}

Action* CurrentAction() {
    Wheel* wheel = CurrentWheel();
    if (!wheel) return nullptr;
    return ResolveActionForSegment(*wheel, g_selectedSegment);
}

std::wstring SegmentDisplayText(const Segment& segment, size_t segmentIndex) {
    Wheel* wheel = CurrentWheel();
    if (wheel && segmentIndex < wheel->segments.size()) {
        Action* action = ResolveActionForSegment(*wheel, static_cast<int>(segmentIndex));
        if (action) {
            if (!action->icon.empty()) return action->icon;
            if (!action->name.empty()) return action->name.substr(0, std::min<size_t>(2, action->name.size()));
        }
    }
    return segment.label.empty() ? L" " : segment.label.substr(0, 2);
}

void SendShortcut(const std::vector<WORD>& keys) {
    if (keys.empty()) return;
    std::vector<INPUT> inputs(keys.size() * 2);
    ZeroMemory(inputs.data(), inputs.size() * sizeof(INPUT));

    for (size_t i = 0; i < keys.size(); ++i) {
        inputs[i].type = INPUT_KEYBOARD;
        inputs[i].ki.wVk = keys[i];
    }
    for (size_t i = 0; i < keys.size(); ++i) {
        size_t upIndex = keys.size() + i;
        size_t downIndex = keys.size() - 1 - i;
        inputs[upIndex].type = INPUT_KEYBOARD;
        inputs[upIndex].ki.wVk = keys[downIndex];
        inputs[upIndex].ki.dwFlags = KEYEVENTF_KEYUP;
    }

    SendInput(static_cast<UINT>(inputs.size()), inputs.data(), sizeof(INPUT));
}

bool IsProcessRunning(const std::wstring& processName) {
    if (processName.empty()) return false;
    PROCESSENTRY32W entry = {};
    entry.dwSize = sizeof(PROCESSENTRY32W);
    HANDLE snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    if (snapshot == INVALID_HANDLE_VALUE) return false;

    bool found = false;
    if (Process32FirstW(snapshot, &entry)) {
        do {
            if (_wcsicmp(entry.szExeFile, processName.c_str()) == 0) {
                found = true;
                break;
            }
        } while (Process32NextW(snapshot, &entry));
    }
    CloseHandle(snapshot);
    return found;
}

void ShellOpen(const std::wstring& target) {
    if (target.empty()) return;
    ShellExecuteW(nullptr, L"open", target.c_str(), nullptr, nullptr, SW_SHOWNORMAL);
}

bool SetClipboardText(const std::wstring& text) {
    if (text.empty()) return false;

    bool opened = false;
    for (int attempt = 0; attempt < 6; ++attempt) {
        if (OpenClipboard(nullptr)) {
            opened = true;
            break;
        }
        Sleep(12);
    }
    if (!opened) return false;

    bool success = false;
    if (EmptyClipboard()) {
        size_t bytes = (text.size() + 1) * sizeof(wchar_t);
        HGLOBAL data = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if (data) {
            void* target = GlobalLock(data);
            if (target) {
                std::memcpy(target, text.c_str(), bytes);
                GlobalUnlock(data);
                if (SetClipboardData(CF_UNICODETEXT, data)) {
                    data = nullptr;
                    success = true;
                }
            }
            if (data) GlobalFree(data);
        }
    }
    CloseClipboard();
    return success;
}

std::wstring ReadClipboardText() {
    bool opened = false;
    for (int attempt = 0; attempt < 6; ++attempt) {
        if (OpenClipboard(nullptr)) {
            opened = true;
            break;
        }
        Sleep(12);
    }
    if (!opened) return {};

    std::wstring text;
    HANDLE data = GetClipboardData(CF_UNICODETEXT);
    if (data) {
        const wchar_t* source = static_cast<const wchar_t*>(GlobalLock(data));
        if (source) {
            text = source;
            GlobalUnlock(data);
        }
    }
    CloseClipboard();
    return text;
}

ClipboardSnapshot SnapshotClipboardState() {
    ClipboardSnapshot snapshot;

    bool opened = false;
    for (int attempt = 0; attempt < 6; ++attempt) {
        if (OpenClipboard(nullptr)) {
            opened = true;
            break;
        }
        Sleep(12);
    }
    if (!opened) return snapshot;

    UINT format = 0;
    while ((format = EnumClipboardFormats(format)) != 0) {
        HANDLE data = GetClipboardData(format);
        if (!data) continue;

        SIZE_T size = GlobalSize(data);
        if (size == 0 || size > kMaxClipboardSnapshotBytes) continue;

        const BYTE* source = static_cast<const BYTE*>(GlobalLock(data));
        if (!source) continue;

        ClipboardFormatData item;
        item.format = format;
        item.bytes.assign(source, source + size);
        GlobalUnlock(data);
        snapshot.formats.push_back(std::move(item));
    }

    CloseClipboard();
    return snapshot;
}

void RestoreClipboardState(const ClipboardSnapshot& snapshot) {
    bool opened = false;
    for (int attempt = 0; attempt < 6; ++attempt) {
        if (OpenClipboard(nullptr)) {
            opened = true;
            break;
        }
        Sleep(12);
    }
    if (!opened) return;

    EmptyClipboard();
    for (const ClipboardFormatData& item : snapshot.formats) {
        if (item.bytes.empty()) continue;
        HGLOBAL copy = GlobalAlloc(GMEM_MOVEABLE, item.bytes.size());
        if (!copy) continue;
        void* target = GlobalLock(copy);
        if (!target) {
            GlobalFree(copy);
            continue;
        }
        std::memcpy(target, item.bytes.data(), item.bytes.size());
        GlobalUnlock(copy);
        if (SetClipboardData(item.format, copy)) {
            copy = nullptr;
        }
        if (copy) GlobalFree(copy);
    }
    CloseClipboard();
}

std::wstring CaptureSelectedText() {
    ClipboardSnapshot snapshot = SnapshotClipboardState();
    std::wstring sentinel = L"__radial_native_clipboard_sentinel__";
    sentinel += std::to_wstring(GetTickCount());

    if (!SetClipboardText(sentinel)) return {};
    SendShortcut({ VK_CONTROL, static_cast<WORD>('C') });

    std::wstring copied;
    DWORD startedAt = GetTickCount();
    do {
        Sleep(20);
        copied = ReadClipboardText();
        if (copied != sentinel) break;
    } while (GetTickCount() - startedAt < kSelectedTextCopyTimeoutMs);

    RestoreClipboardState(snapshot);
    return copied == sentinel ? L"" : copied;
}

Action CreateClipboardTextSlotAction(const std::wstring& text) {
    Action action;
    std::wstring preview = text.substr(0, std::min<size_t>(18, text.size()));
    action.name = preview.empty() ? L"Clipboard text" : L"Text: " + preview;
    action.icon = L"Txt";
    action.type = L"PASTE_TEXT";
    action.text = text;
    return action;
}

bool ResolveClipboardSlot(const Action& action, int& wheelIndex, int& segmentIndex, Segment*& segment) {
    wheelIndex = -1;
    segmentIndex = action.segmentIndex >= 0 ? action.segmentIndex : g_selectedSegment;
    segment = nullptr;

    if (action.wheelIndex >= 0 &&
        action.wheelIndex < static_cast<int>(g_config.wheels.size()) &&
        IsClipboardWheel(g_config.wheels[static_cast<size_t>(action.wheelIndex)])) {
        wheelIndex = action.wheelIndex;
    } else {
        for (size_t i = 0; i < g_config.wheels.size(); ++i) {
            if (IsClipboardWheel(g_config.wheels[i])) {
                wheelIndex = static_cast<int>(i);
                break;
            }
        }
    }

    if (wheelIndex < 0) return false;
    Wheel& wheel = g_config.wheels[static_cast<size_t>(wheelIndex)];
    if (segmentIndex < 0 || segmentIndex >= static_cast<int>(wheel.segments.size())) return false;
    segment = &wheel.segments[static_cast<size_t>(segmentIndex)];
    return true;
}

void SaveClipboardSlot(const Action& action, bool selectedText) {
    int wheelIndex = -1;
    int segmentIndex = -1;
    Segment* segment = nullptr;
    if (!ResolveClipboardSlot(action, wheelIndex, segmentIndex, segment) || !segment) return;

    std::wstring text = selectedText ? CaptureSelectedText() : ReadClipboardText();
    if (text.empty()) return;

    segment->items.clear();
    segment->items.push_back(CreateClipboardTextSlotAction(text));
    SaveConfig();
}

void ClearClipboardSlot(const Action& action) {
    int wheelIndex = -1;
    int segmentIndex = -1;
    Segment* segment = nullptr;
    if (!ResolveClipboardSlot(action, wheelIndex, segmentIndex, segment) || !segment) return;

    segment->items.clear();
    SaveConfig();
}

void PasteText(const std::wstring& text) {
    if (!SetClipboardText(text)) return;
    Sleep(20);
    SendShortcut({ VK_CONTROL, static_cast<WORD>('V') });
}

struct ScopedComInit {
    HRESULT hr = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
    bool uninitialize = SUCCEEDED(hr);

    ~ScopedComInit() {
        if (uninitialize) CoUninitialize();
    }

    bool usable() const {
        return SUCCEEDED(hr) || hr == RPC_E_CHANGED_MODE;
    }
};

int Base64Value(char c) {
    if (c >= 'A' && c <= 'Z') return c - 'A';
    if (c >= 'a' && c <= 'z') return 26 + c - 'a';
    if (c >= '0' && c <= '9') return 52 + c - '0';
    if (c == '+') return 62;
    if (c == '/') return 63;
    return -1;
}

std::optional<std::vector<BYTE>> DecodeBase64Payload(const std::string& payload) {
    std::vector<BYTE> bytes;
    bytes.reserve(payload.size() * 3 / 4);

    int accumulator = 0;
    int bits = -8;
    bool paddingStarted = false;
    for (char c : payload) {
        unsigned char uc = static_cast<unsigned char>(c);
        if (std::isspace(uc)) continue;
        if (c == '=') {
            paddingStarted = true;
            continue;
        }
        int value = Base64Value(c);
        if (value < 0 || paddingStarted) return std::nullopt;
        accumulator = (accumulator << 6) | value;
        bits += 6;
        if (bits >= 0) {
            bytes.push_back(static_cast<BYTE>((accumulator >> bits) & 0xff));
            bits -= 8;
        }
    }

    return bytes;
}

bool ContainsInsensitive(const std::string& value, const char* needle) {
    size_t needleLength = std::strlen(needle);
    if (needleLength == 0) return true;
    if (value.size() < needleLength) return false;

    for (size_t i = 0; i <= value.size() - needleLength; ++i) {
        bool matched = true;
        for (size_t j = 0; j < needleLength; ++j) {
            if (std::tolower(static_cast<unsigned char>(value[i + j])) !=
                std::tolower(static_cast<unsigned char>(needle[j]))) {
                matched = false;
                break;
            }
        }
        if (matched) return true;
    }
    return false;
}

std::optional<std::vector<BYTE>> DecodeImageDataUrl(const std::string& dataUrl) {
    size_t comma = dataUrl.find(',');
    if (comma == std::string::npos) return std::nullopt;

    std::string header = dataUrl.substr(0, comma);
    if (!StartsWithInsensitive(header, "data:image/")) return std::nullopt;
    if (!ContainsInsensitive(header, ";base64")) return std::nullopt;

    return DecodeBase64Payload(dataUrl.substr(comma + 1));
}

bool CreateDibFromImageBytes(const std::vector<BYTE>& imageBytes, HGLOBAL& dib) {
    dib = nullptr;
    if (imageBytes.empty()) return false;

    ScopedComInit com;
    if (!com.usable()) return false;

    ComPtr<IWICImagingFactory> factory;
    HRESULT hr = CoCreateInstance(
        CLSID_WICImagingFactory,
        nullptr,
        CLSCTX_INPROC_SERVER,
        IID_PPV_ARGS(factory.GetAddressOf()));
    if (FAILED(hr)) return false;

    HGLOBAL imageGlobal = GlobalAlloc(GMEM_MOVEABLE, imageBytes.size());
    if (!imageGlobal) return false;

    void* imageTarget = GlobalLock(imageGlobal);
    if (!imageTarget) {
        GlobalFree(imageGlobal);
        return false;
    }
    std::memcpy(imageTarget, imageBytes.data(), imageBytes.size());
    GlobalUnlock(imageGlobal);

    ComPtr<IStream> stream;
    hr = CreateStreamOnHGlobal(imageGlobal, TRUE, stream.GetAddressOf());
    if (FAILED(hr)) {
        GlobalFree(imageGlobal);
        return false;
    }
    imageGlobal = nullptr;

    ComPtr<IWICBitmapDecoder> decoder;
    hr = factory->CreateDecoderFromStream(
        stream.Get(),
        nullptr,
        WICDecodeMetadataCacheOnLoad,
        decoder.GetAddressOf());
    if (FAILED(hr)) return false;

    ComPtr<IWICBitmapFrameDecode> frame;
    hr = decoder->GetFrame(0, frame.GetAddressOf());
    if (FAILED(hr)) return false;

    UINT width = 0;
    UINT height = 0;
    hr = frame->GetSize(&width, &height);
    if (FAILED(hr) || width == 0 || height == 0 || width > 16384 || height > 16384) return false;
    if (width > std::numeric_limits<UINT>::max() / 4) return false;

    UINT stride = width * 4;
    if (height > std::numeric_limits<size_t>::max() / stride) return false;
    size_t pixelBytes = static_cast<size_t>(stride) * static_cast<size_t>(height);
    if (pixelBytes > std::numeric_limits<DWORD>::max()) return false;
    if (pixelBytes > std::numeric_limits<size_t>::max() - sizeof(BITMAPINFOHEADER)) return false;

    ComPtr<IWICFormatConverter> converter;
    hr = factory->CreateFormatConverter(converter.GetAddressOf());
    if (FAILED(hr)) return false;

    hr = converter->Initialize(
        frame.Get(),
        GUID_WICPixelFormat32bppBGRA,
        WICBitmapDitherTypeNone,
        nullptr,
        0.0,
        WICBitmapPaletteTypeCustom);
    if (FAILED(hr)) return false;

    HGLOBAL dibGlobal = GlobalAlloc(GMEM_MOVEABLE, sizeof(BITMAPINFOHEADER) + pixelBytes);
    if (!dibGlobal) return false;

    BYTE* dibTarget = static_cast<BYTE*>(GlobalLock(dibGlobal));
    if (!dibTarget) {
        GlobalFree(dibGlobal);
        return false;
    }

    auto* header = reinterpret_cast<BITMAPINFOHEADER*>(dibTarget);
    ZeroMemory(header, sizeof(BITMAPINFOHEADER));
    header->biSize = sizeof(BITMAPINFOHEADER);
    header->biWidth = static_cast<LONG>(width);
    header->biHeight = -static_cast<LONG>(height);
    header->biPlanes = 1;
    header->biBitCount = 32;
    header->biCompression = BI_RGB;
    header->biSizeImage = static_cast<DWORD>(pixelBytes);

    hr = converter->CopyPixels(
        nullptr,
        stride,
        static_cast<UINT>(pixelBytes),
        dibTarget + sizeof(BITMAPINFOHEADER));
    GlobalUnlock(dibGlobal);

    if (FAILED(hr)) {
        GlobalFree(dibGlobal);
        return false;
    }

    dib = dibGlobal;
    return true;
}

std::vector<BYTE> ProbeBmpBytes() {
    return {
        0x42, 0x4d, 0x3a, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x36, 0x00, 0x00, 0x00, 0x28, 0x00,
        0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00,
        0x00, 0x00, 0x01, 0x00, 0x20, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x13, 0x0b,
        0x00, 0x00, 0x13, 0x0b, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff,
    };
}

bool CanDecodeImageDataUrl(const std::string& dataUrl) {
    auto imageBytes = DecodeImageDataUrl(dataUrl);
    if (!imageBytes || imageBytes->empty()) return false;

    HGLOBAL dib = nullptr;
    bool ok = CreateDibFromImageBytes(*imageBytes, dib);
    if (dib) GlobalFree(dib);
    return ok;
}

bool SetClipboardImageFromDataUrl(const std::string& dataUrl) {
    auto imageBytes = DecodeImageDataUrl(dataUrl);
    if (!imageBytes) return false;

    HGLOBAL dib = nullptr;
    if (!CreateDibFromImageBytes(*imageBytes, dib)) return false;

    bool opened = false;
    for (int attempt = 0; attempt < 6; ++attempt) {
        if (OpenClipboard(nullptr)) {
            opened = true;
            break;
        }
        Sleep(12);
    }
    if (!opened) {
        GlobalFree(dib);
        return false;
    }

    bool success = false;
    if (EmptyClipboard() && SetClipboardData(CF_DIB, dib)) {
        dib = nullptr;
        success = true;
    }
    CloseClipboard();
    if (dib) GlobalFree(dib);
    return success;
}

bool ProbePasteImageSupport() {
    HGLOBAL dib = nullptr;
    bool ok = CreateDibFromImageBytes(ProbeBmpBytes(), dib);
    if (dib) GlobalFree(dib);
    return ok;
}

void PasteImage(const std::string& dataUrl) {
    if (!SetClipboardImageFromDataUrl(dataUrl)) return;
    Sleep(20);
    SendShortcut({ VK_CONTROL, static_cast<WORD>('V') });
}

void ExecuteAction(Action* action) {
    if (!action) return;

    if (action->type == L"COMMAND") {
        SendShortcut(action->shortcut);
        return;
    }

    if (action->type == L"ACTIVATE_OR_LAUNCH") {
        if (!action->processName.empty() && IsProcessRunning(action->processName) && !action->shortcut.empty()) {
            SendShortcut(action->shortcut);
            return;
        }
        if (action->processName.empty() && !action->shortcut.empty()) {
            SendShortcut(action->shortcut);
            return;
        }
        ShellOpen(action->path);
        return;
    }

    if (action->type == L"OPEN_PATH") {
        ShellOpen(action->path);
        return;
    }

    if (action->type == L"OPEN_URL") {
        ShellOpen(action->url);
        return;
    }

    if (action->type == L"PASTE_TEXT") {
        PasteText(action->text);
        return;
    }

    if (action->type == L"PASTE_IMAGE") {
        PasteImage(action->imageDataUrl);
        return;
    }

    if (action->type == L"CLIPBOARD_SAVE_SELECTION") {
        SaveClipboardSlot(*action, true);
        return;
    }

    if (action->type == L"CLIPBOARD_SAVE_CLIPBOARD") {
        SaveClipboardSlot(*action, false);
        return;
    }

    if (action->type == L"CLIPBOARD_CLEAR_SLOT") {
        ClearClipboardSlot(*action);
    }
}

void ResetSelectionForWheel() {
    Wheel* wheel = CurrentWheel();
    g_selectedSegment = -1;
    if (wheel) {
        g_itemSelection.assign(wheel->segments.size(), 0);
    } else {
        g_itemSelection.clear();
    }
}

void CycleWheel(int delta) {
    if (g_config.wheels.empty()) return;
    int count = static_cast<int>(g_config.wheels.size());
    g_currentWheel = (g_currentWheel + delta + count) % count;
    ResetSelectionForWheel();
    ResetSegmentActivation();
    g_overlayDirty = true;
}

void CycleSelectedItem(int delta) {
    Wheel* wheel = CurrentWheel();
    if (!wheel || g_selectedSegment < 0 || g_selectedSegment >= static_cast<int>(wheel->segments.size())) return;
    Segment& segment = wheel->segments[static_cast<size_t>(g_selectedSegment)];
    int count = ItemCountForSegment(*wheel, segment);
    if (count <= 1) return;
    if (g_itemSelection.size() != wheel->segments.size()) g_itemSelection.assign(wheel->segments.size(), 0);
    int& index = g_itemSelection[static_cast<size_t>(g_selectedSegment)];
    index = (index + delta + count) % count;
    g_overlayDirty = true;
}

int SelectionIndexForInputVector(double x, double y, int segmentCount) {
    if (segmentCount <= 0) return -1;
    double deadzone = g_settings.inputDeadzone;
    double distanceSq = x * x + y * y;
    if (distanceSq < deadzone * deadzone) {
        return -1;
    }

    double angle = std::atan2(y, x) * 180.0 / kPi + 90.0;
    while (angle < 0.0) angle += 360.0;
    while (angle >= 360.0) angle -= 360.0;

    int index = static_cast<int>(angle / (360.0 / segmentCount));
    return std::clamp(index, 0, segmentCount - 1);
}

void UpdateSelection() {
    Wheel* wheel = CurrentWheel();
    if (!wheel || wheel->segments.empty()) {
        g_selectedSegment = -1;
        return;
    }

    g_selectedSegment = SelectionIndexForInputVector(
        g_inputX,
        g_inputY,
        static_cast<int>(wheel->segments.size()));
}

const NativeTheme& CurrentTheme() {
    static NativeTheme fallback;
    if (g_themeConfig.presets.empty()) return g_themeConfig.base.id.empty() ? fallback : g_themeConfig.base;

    std::wstring themeId = g_themeConfig.defaultPresetId;
    if (!g_config.wheels.empty() && g_currentWheel >= 0 && g_currentWheel < static_cast<int>(g_config.wheels.size())) {
        const std::wstring& wheelThemeId = g_config.wheels[static_cast<size_t>(g_currentWheel)].themeId;
        if (!wheelThemeId.empty()) themeId = wheelThemeId;
    }

    for (const NativeTheme& theme : g_themeConfig.presets) {
        if (theme.id == themeId) return theme;
    }
    for (const NativeTheme& theme : g_themeConfig.presets) {
        if (theme.id == g_themeConfig.defaultPresetId) return theme;
    }
    return g_themeConfig.presets.front();
}

const NativeSkinPreset* CurrentSkin() {
    if (g_themeConfig.skinPresets.empty()) return nullptr;

    std::wstring skinId = g_themeConfig.defaultSkinId;
    if (!g_config.wheels.empty() && g_currentWheel >= 0 && g_currentWheel < static_cast<int>(g_config.wheels.size())) {
        const std::wstring& wheelSkinId = g_config.wheels[static_cast<size_t>(g_currentWheel)].skinId;
        if (!wheelSkinId.empty()) skinId = wheelSkinId;
    }

    for (const NativeSkinPreset& preset : g_themeConfig.skinPresets) {
        if (preset.id == skinId) return &preset;
    }
    for (const NativeSkinPreset& preset : g_themeConfig.skinPresets) {
        if (preset.id == g_themeConfig.defaultSkinId) return &preset;
    }
    return &g_themeConfig.skinPresets.front();
}

std::wstring CurrentSkinId() {
    if (const NativeSkinPreset* skin = CurrentSkin()) return skin->id;
    return {};
}

std::wstring CurrentSkinTextureKind() {
    if (const NativeSkinPreset* skin = CurrentSkin()) {
        return skin->textureKind.empty() ? L"noise" : skin->textureKind;
    }
    return L"noise";
}

bool CurrentSkinHasImageTexture() {
    if (const NativeSkinPreset* skin = CurrentSkin()) return skin->hasImageTexture;
    return false;
}

int CurrentSkinDetailLevel() {
    if (g_settings.performanceMode == L"performance") return 0;
    if (g_settings.performanceMode == L"quality") return 2;
    return 1;
}

std::wstring NormalizeTextureKind(std::wstring textureKind) {
    if (textureKind.empty()) return L"noise";
    std::transform(textureKind.begin(), textureKind.end(), textureKind.begin(), [](wchar_t ch) {
        if (ch >= L'A' && ch <= L'Z') return static_cast<wchar_t>(ch - L'A' + L'a');
        return ch;
    });
    return textureKind;
}

FLOAT CurrentWheelScale() {
    return std::clamp(g_settings.wheelScale, kWheelScaleMin, kWheelScaleMax);
}

FLOAT CurrentActiveSegmentGrowthScale() {
    return std::clamp(g_settings.activeSegmentGrowthScale, kActiveGrowthScaleMin, kActiveGrowthScaleMax);
}

FLOAT CurrentAnimationDurationMs() {
    const NativeTheme& theme = CurrentTheme();
    if (g_settings.performanceMode == L"performance") {
        return std::min(theme.animationDurationMs, 80.0f);
    }
    return theme.animationDurationMs;
}

D2D1_COLOR_F CurrentBackdropColor() {
    D2D1_COLOR_F backdrop = CurrentTheme().backdrop;
    if (g_settings.performanceMode == L"performance") {
        backdrop.a = std::min(backdrop.a, 0.08f);
    }
    return backdrop;
}

FLOAT CurrentSkinIntensityScale() {
    if (g_settings.performanceMode == L"quality") return 1.0f;
    if (g_settings.performanceMode == L"performance") return 0.0f;
    return 0.62f;
}

NativeSkinLayerProfile CurrentSkinLayerProfile() {
    NativeSkinLayerProfile profile;
    profile.available = CurrentSkin() != nullptr;
    profile.imageTextureSupported = false;
    profile.imageTextureFallback = CurrentSkinHasImageTexture();
    profile.detailLevel = CurrentSkinDetailLevel();
    profile.textureKind = CurrentSkinTextureKind();
    profile.textureLayerEnabled = profile.detailLevel > 0;
    profile.tintEnabled = profile.detailLevel > 0;
    profile.shadowEnabled = profile.detailLevel > 0;
    profile.rimEnabled = profile.detailLevel > 0;
    profile.highlightEnabled = profile.detailLevel > 0;
    if (g_settings.performanceMode == L"performance") {
        profile.tintEnabled = false;
        profile.shadowEnabled = false;
        profile.rimEnabled = false;
        profile.highlightEnabled = false;
        profile.textureLayerEnabled = false;
    }
    if (g_settings.performanceMode == L"quality") {
        profile.textureLayerEnabled = true;
        profile.highlightEnabled = true;
        profile.shadowEnabled = true;
    }
    return profile;
}

D2D1_COLOR_F SegmentColor(bool selected) {
    const NativeTheme& theme = CurrentTheme();
    return selected ? theme.activeSegment : theme.segment;
}

D2D1_COLOR_F TextColor(bool selected) {
    const NativeTheme& theme = CurrentTheme();
    return selected ? theme.activeText : theme.text;
}

D2D1_COLOR_F MixColor(D2D1_COLOR_F from, D2D1_COLOR_F to, FLOAT t) {
    t = std::clamp(t, 0.0f, 1.0f);
    return D2D1::ColorF(
        from.r + (to.r - from.r) * t,
        from.g + (to.g - from.g) * t,
        from.b + (to.b - from.b) * t,
        from.a + (to.a - from.a) * t);
}

D2D1_COLOR_F WithAlpha(D2D1_COLOR_F color, FLOAT alpha) {
    color.a = std::clamp(alpha, 0.0f, 1.0f);
    return color;
}

D2D1_COLOR_F MaterialColor(D2D1_COLOR_F color, FLOAT opacity, FLOAT intensity) {
    color.a = std::clamp(color.a * opacity * intensity, 0.0f, 1.0f);
    return color;
}

D2D1_POINT_2F PointOnCircle(FLOAT cx, FLOAT cy, FLOAT radius, FLOAT angleDegrees) {
    double radians = angleDegrees * kPi / 180.0;
    return D2D1::Point2F(
        cx + static_cast<FLOAT>(std::cos(radians) * radius),
        cy + static_cast<FLOAT>(std::sin(radians) * radius));
}

HRESULT CreateCenteredTextFormat(
    const wchar_t* family,
    FLOAT size,
    DWRITE_FONT_WEIGHT weight,
    ComPtr<IDWriteTextFormat>& format) {
    HRESULT hr = g_dwriteFactory->CreateTextFormat(
        family,
        nullptr,
        weight,
        DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_STRETCH_NORMAL,
        size,
        L"zh-CN",
        format.ReleaseAndGetAddressOf());
    if (FAILED(hr)) return hr;

    format->SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
    format->SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
    format->SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
    return S_OK;
}

RenderProbeResult ProbeRenderBackend() {
    RenderProbeResult result;
    HWND probeWindow = nullptr;
    ComPtr<IDCompositionSurface> probeSurface;
    bool surfaceDrawOpen = false;

    auto fail = [&](HRESULT hr, const wchar_t* stage) {
        if (surfaceDrawOpen && probeSurface) {
            probeSurface->EndDraw();
            surfaceDrawOpen = false;
        }
        if (probeWindow) {
            DestroyWindow(probeWindow);
            probeWindow = nullptr;
        }
        result.ok = false;
        result.hr = hr;
        result.stage = stage;
        return result;
    };

    UINT deviceFlags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
    D3D_FEATURE_LEVEL featureLevels[] = {
        D3D_FEATURE_LEVEL_11_1,
        D3D_FEATURE_LEVEL_11_0,
        D3D_FEATURE_LEVEL_10_1,
        D3D_FEATURE_LEVEL_10_0,
    };
    D3D_FEATURE_LEVEL createdLevel = D3D_FEATURE_LEVEL_11_0;

    ComPtr<ID3D11Device> d3dDevice;
    HRESULT hr = D3D11CreateDevice(
        nullptr,
        D3D_DRIVER_TYPE_HARDWARE,
        nullptr,
        deviceFlags,
        featureLevels,
        ARRAYSIZE(featureLevels),
        D3D11_SDK_VERSION,
        d3dDevice.GetAddressOf(),
        &createdLevel,
        nullptr);

    if (FAILED(hr)) {
        result.usedWarp = true;
        hr = D3D11CreateDevice(
            nullptr,
            D3D_DRIVER_TYPE_WARP,
            nullptr,
            deviceFlags,
            featureLevels,
            ARRAYSIZE(featureLevels),
            D3D11_SDK_VERSION,
            d3dDevice.GetAddressOf(),
            &createdLevel,
            nullptr);
    }
    if (FAILED(hr)) return fail(hr, L"d3d11");
    result.d3d11 = true;

    ComPtr<IDXGIDevice> dxgiDevice;
    hr = d3dDevice.As(&dxgiDevice);
    if (FAILED(hr)) return fail(hr, L"dxgi");
    result.dxgi = true;

    D2D1_FACTORY_OPTIONS factoryOptions = {};
    ComPtr<ID2D1Factory1> d2dFactory;
    hr = D2D1CreateFactory(
        D2D1_FACTORY_TYPE_SINGLE_THREADED,
        __uuidof(ID2D1Factory1),
        &factoryOptions,
        reinterpret_cast<void**>(d2dFactory.GetAddressOf()));
    if (FAILED(hr)) return fail(hr, L"direct2dFactory");

    ComPtr<ID2D1Device> d2dDevice;
    hr = d2dFactory->CreateDevice(dxgiDevice.Get(), d2dDevice.GetAddressOf());
    if (FAILED(hr)) return fail(hr, L"direct2dDevice");

    ComPtr<ID2D1DeviceContext> d2dContext;
    hr = d2dDevice->CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE, d2dContext.GetAddressOf());
    if (FAILED(hr)) return fail(hr, L"direct2dContext");
    d2dContext->SetUnitMode(D2D1_UNIT_MODE_PIXELS);
    result.direct2d = true;

    ComPtr<IDWriteFactory> dwriteFactory;
    hr = DWriteCreateFactory(
        DWRITE_FACTORY_TYPE_SHARED,
        __uuidof(IDWriteFactory),
        reinterpret_cast<IUnknown**>(dwriteFactory.GetAddressOf()));
    if (FAILED(hr)) return fail(hr, L"directWrite");
    result.directWrite = true;

    ComPtr<IDCompositionDevice> dcompDevice;
    hr = DCompositionCreateDevice(
        dxgiDevice.Get(),
        __uuidof(IDCompositionDevice),
        reinterpret_cast<void**>(dcompDevice.GetAddressOf()));
    if (FAILED(hr)) return fail(hr, L"directComposition");
    result.directComposition = true;

    probeWindow = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP,
        L"STATIC",
        L"RadialNativeRenderProbe",
        WS_POPUP,
        0,
        0,
        8,
        8,
        nullptr,
        nullptr,
        g_instance,
        nullptr);
    if (!probeWindow) return fail(HRESULT_FROM_WIN32(GetLastError()), L"probeWindow");

    ComPtr<IDCompositionTarget> dcompTarget;
    hr = dcompDevice->CreateTargetForHwnd(probeWindow, TRUE, dcompTarget.GetAddressOf());
    if (FAILED(hr)) return fail(hr, L"compositionTarget");

    ComPtr<IDCompositionVisual> dcompVisual;
    hr = dcompDevice->CreateVisual(dcompVisual.GetAddressOf());
    if (FAILED(hr)) return fail(hr, L"compositionVisual");

    hr = dcompTarget->SetRoot(dcompVisual.Get());
    if (FAILED(hr)) return fail(hr, L"compositionRoot");
    result.compositionTarget = true;

    hr = dcompDevice->CreateSurface(
        8,
        8,
        DXGI_FORMAT_B8G8R8A8_UNORM,
        DXGI_ALPHA_MODE_PREMULTIPLIED,
        probeSurface.GetAddressOf());
    if (FAILED(hr)) return fail(hr, L"compositionSurface");

    hr = dcompVisual->SetContent(probeSurface.Get());
    if (FAILED(hr)) return fail(hr, L"compositionContent");
    result.compositionSurface = true;

    POINT offset = {};
    ComPtr<IDXGISurface> dxgiSurface;
    hr = probeSurface->BeginDraw(
        nullptr,
        __uuidof(IDXGISurface),
        reinterpret_cast<void**>(dxgiSurface.GetAddressOf()),
        &offset);
    if (FAILED(hr)) return fail(hr, L"surfaceBeginDraw");
    surfaceDrawOpen = true;

    D2D1_BITMAP_PROPERTIES1 bitmapProperties = D2D1::BitmapProperties1(
        D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
        D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_PREMULTIPLIED),
        96.0f,
        96.0f);
    ComPtr<ID2D1Bitmap1> targetBitmap;
    hr = d2dContext->CreateBitmapFromDxgiSurface(dxgiSurface.Get(), &bitmapProperties, targetBitmap.GetAddressOf());
    if (FAILED(hr)) return fail(hr, L"direct2dTargetBitmap");

    d2dContext->SetTarget(targetBitmap.Get());
    d2dContext->SetTransform(D2D1::Matrix3x2F::Translation(
        static_cast<FLOAT>(offset.x),
        static_cast<FLOAT>(offset.y)));
    d2dContext->BeginDraw();
    d2dContext->Clear(D2D1::ColorF(0.0f, 0.0f, 0.0f, 0.0f));
    hr = d2dContext->EndDraw();
    d2dContext->SetTarget(nullptr);
    if (FAILED(hr)) return fail(hr, L"direct2dEndDraw");

    hr = probeSurface->EndDraw();
    surfaceDrawOpen = false;
    if (FAILED(hr)) return fail(hr, L"surfaceEndDraw");

    hr = dcompDevice->Commit();
    if (FAILED(hr)) return fail(hr, L"compositionCommit");

    DestroyWindow(probeWindow);
    probeWindow = nullptr;

    result.ok = true;
    result.draw = true;
    result.hr = S_OK;
    result.stage = L"ok";
    return result;
}

bool EnsureRenderResources(int width, int height) {
    if (width <= 0 || height <= 0 || !g_overlayWindow) return false;

    if (!g_dcompDevice) {
        UINT deviceFlags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
        D3D_FEATURE_LEVEL featureLevels[] = {
            D3D_FEATURE_LEVEL_11_1,
            D3D_FEATURE_LEVEL_11_0,
            D3D_FEATURE_LEVEL_10_1,
            D3D_FEATURE_LEVEL_10_0,
        };
        D3D_FEATURE_LEVEL createdLevel = D3D_FEATURE_LEVEL_11_0;
        HRESULT hr = D3D11CreateDevice(
            nullptr,
            D3D_DRIVER_TYPE_HARDWARE,
            nullptr,
            deviceFlags,
            featureLevels,
            ARRAYSIZE(featureLevels),
            D3D11_SDK_VERSION,
            g_d3dDevice.GetAddressOf(),
            &createdLevel,
            nullptr);

        if (FAILED(hr)) {
            hr = D3D11CreateDevice(
                nullptr,
                D3D_DRIVER_TYPE_WARP,
                nullptr,
                deviceFlags,
                featureLevels,
                ARRAYSIZE(featureLevels),
                D3D11_SDK_VERSION,
                g_d3dDevice.GetAddressOf(),
                &createdLevel,
                nullptr);
        }
        if (FAILED(hr)) return false;

        hr = g_d3dDevice.As(&g_dxgiDevice);
        if (FAILED(hr)) return false;

        D2D1_FACTORY_OPTIONS factoryOptions = {};
        hr = D2D1CreateFactory(
            D2D1_FACTORY_TYPE_SINGLE_THREADED,
            __uuidof(ID2D1Factory1),
            &factoryOptions,
            reinterpret_cast<void**>(g_d2dFactory.GetAddressOf()));
        if (FAILED(hr)) return false;

        hr = g_d2dFactory->CreateDevice(g_dxgiDevice.Get(), g_d2dDevice.GetAddressOf());
        if (FAILED(hr)) return false;

        hr = g_d2dDevice->CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE, g_d2dContext.GetAddressOf());
        if (FAILED(hr)) return false;
        g_d2dContext->SetUnitMode(D2D1_UNIT_MODE_PIXELS);

        hr = DWriteCreateFactory(
            DWRITE_FACTORY_TYPE_SHARED,
            __uuidof(IDWriteFactory),
            reinterpret_cast<IUnknown**>(g_dwriteFactory.GetAddressOf()));
        if (FAILED(hr)) return false;

        if (FAILED(CreateCenteredTextFormat(L"Segoe UI Emoji", 26.0f, DWRITE_FONT_WEIGHT_NORMAL, g_iconTextFormat))) return false;
        if (FAILED(CreateCenteredTextFormat(L"Segoe UI", 24.0f, DWRITE_FONT_WEIGHT_SEMI_BOLD, g_shortTextFormat))) return false;
        if (FAILED(CreateCenteredTextFormat(L"Microsoft YaHei UI", 17.0f, DWRITE_FONT_WEIGHT_SEMI_BOLD, g_titleTextFormat))) return false;
        if (FAILED(CreateCenteredTextFormat(L"Microsoft YaHei UI", 12.0f, DWRITE_FONT_WEIGHT_NORMAL, g_bodyTextFormat))) return false;

        hr = DCompositionCreateDevice(
            g_dxgiDevice.Get(),
            __uuidof(IDCompositionDevice),
            reinterpret_cast<void**>(g_dcompDevice.GetAddressOf()));
        if (FAILED(hr)) return false;

        hr = g_dcompDevice->CreateTargetForHwnd(g_overlayWindow, TRUE, g_dcompTarget.GetAddressOf());
        if (FAILED(hr)) return false;

        hr = g_dcompDevice->CreateVisual(g_dcompVisual.GetAddressOf());
        if (FAILED(hr)) return false;

        hr = g_dcompTarget->SetRoot(g_dcompVisual.Get());
        if (FAILED(hr)) return false;
    }

    if (!g_dcompSurface || g_overlayPixelWidth != width || g_overlayPixelHeight != height) {
        g_dcompSurface.Reset();
        HRESULT hr = g_dcompDevice->CreateSurface(
            width,
            height,
            DXGI_FORMAT_B8G8R8A8_UNORM,
            DXGI_ALPHA_MODE_PREMULTIPLIED,
            g_dcompSurface.GetAddressOf());
        if (FAILED(hr)) return false;

        hr = g_dcompVisual->SetContent(g_dcompSurface.Get());
        if (FAILED(hr)) return false;

        g_overlayPixelWidth = width;
        g_overlayPixelHeight = height;
        g_dcompDevice->Commit();
    }

    return true;
}

void AddPieSegment(
    ID2D1GeometrySink* sink,
    FLOAT cx,
    FLOAT cy,
    FLOAT innerRadius,
    FLOAT outerRadius,
    FLOAT startAngle,
    FLOAT sweep) {
    FLOAT endAngle = startAngle + sweep;
    D2D1_POINT_2F outerStart = PointOnCircle(cx, cy, outerRadius, startAngle);
    D2D1_POINT_2F outerEnd = PointOnCircle(cx, cy, outerRadius, endAngle);
    D2D1_POINT_2F innerStart = PointOnCircle(cx, cy, innerRadius, endAngle);
    D2D1_POINT_2F innerEnd = PointOnCircle(cx, cy, innerRadius, startAngle);
    D2D1_ARC_SIZE arcSize = std::fabs(sweep) > 180.0f ? D2D1_ARC_SIZE_LARGE : D2D1_ARC_SIZE_SMALL;

    sink->BeginFigure(outerStart, D2D1_FIGURE_BEGIN_FILLED);
    sink->AddArc(D2D1::ArcSegment(
        outerEnd,
        D2D1::SizeF(outerRadius, outerRadius),
        0.0f,
        D2D1_SWEEP_DIRECTION_CLOCKWISE,
        arcSize));
    sink->AddLine(innerStart);
    sink->AddArc(D2D1::ArcSegment(
        innerEnd,
        D2D1::SizeF(innerRadius, innerRadius),
        0.0f,
        D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
        arcSize));
    sink->EndFigure(D2D1_FIGURE_END_CLOSED);
}

void DrawSkinShadow(ID2D1SolidColorBrush* brush, FLOAT cx, FLOAT cy, FLOAT outerRadius, FLOAT scale) {
    const NativeSkinPreset* skin = CurrentSkin();
    FLOAT intensity = CurrentSkinIntensityScale();
    if (!skin || intensity <= 0.0f || skin->material.shadowOpacity <= 0.0f) return;

    FLOAT blur = std::min(skin->material.shadowBlur * scale, 96.0f);
    FLOAT radiusSteps[] = { 0.18f, 0.34f, 0.52f };
    FLOAT alphaSteps[] = { 0.36f, 0.20f, 0.10f };
    for (int i = 0; i < 3; ++i) {
        D2D1_COLOR_F color = MaterialColor(skin->material.shadow, skin->material.shadowOpacity * alphaSteps[i], intensity);
        if (color.a <= 0.001f) continue;
        brush->SetColor(color);
        FLOAT radius = outerRadius + blur * radiusSteps[i] + 2.0f * scale;
        g_d2dContext->FillEllipse(D2D1::Ellipse(D2D1::Point2F(cx, cy), radius, radius), brush);
    }
}

void DrawSkinSurface(ID2D1SolidColorBrush* brush, FLOAT cx, FLOAT cy, FLOAT outerRadius, FLOAT scale) {
    const NativeSkinPreset* skin = CurrentSkin();
    FLOAT intensity = CurrentSkinIntensityScale();
    if (!skin || intensity <= 0.0f) return;

    D2D1_COLOR_F tint = MaterialColor(skin->material.tint, skin->material.tintOpacity, intensity);
    if (tint.a > 0.001f) {
        brush->SetColor(tint);
        FLOAT radius = outerRadius + std::max(2.0f, skin->material.rimWidth * scale);
        g_d2dContext->FillEllipse(D2D1::Ellipse(D2D1::Point2F(cx, cy), radius, radius), brush);
    }

    D2D1_COLOR_F highlight = MaterialColor(skin->material.highlight, skin->material.highlightOpacity * 0.62f, intensity);
    if (highlight.a > 0.001f) {
        brush->SetColor(highlight);
        g_d2dContext->FillEllipse(
            D2D1::Ellipse(
                D2D1::Point2F(cx - outerRadius * 0.22f, cy - outerRadius * 0.30f),
                outerRadius * 0.46f,
                outerRadius * 0.24f),
            brush);
    }
}

void DrawSkinTextureDots(ID2D1SolidColorBrush* brush, FLOAT cx, FLOAT cy, FLOAT radius, FLOAT scale, int count, FLOAT dotRadius) {
    for (int i = 0; i < count; ++i) {
        FLOAT angle = static_cast<FLOAT>((i * 137.5) * kPi / 180.0);
        FLOAT distance = radius * (0.24f + 0.58f * static_cast<FLOAT>((i * 29) % 100) / 100.0f);
        FLOAT x = cx + std::cos(angle) * distance;
        FLOAT y = cy + std::sin(angle) * distance;
        FLOAT r = dotRadius * scale * (0.72f + 0.28f * static_cast<FLOAT>(i % 3));
        g_d2dContext->FillEllipse(D2D1::Ellipse(D2D1::Point2F(x, y), r, r), brush);
    }
}

void DrawSkinTextureChords(ID2D1SolidColorBrush* brush, FLOAT cx, FLOAT cy, FLOAT radius, FLOAT scale, int count, FLOAT angleDegrees, FLOAT width) {
    FLOAT radians = angleDegrees * static_cast<FLOAT>(kPi) / 180.0f;
    FLOAT ux = std::cos(radians);
    FLOAT uy = std::sin(radians);
    FLOAT nx = -uy;
    FLOAT ny = ux;
    for (int i = 0; i < count; ++i) {
        FLOAT t = count <= 1 ? 0.0f : -0.68f + 1.36f * static_cast<FLOAT>(i) / static_cast<FLOAT>(count - 1);
        FLOAT offset = radius * t;
        FLOAT half = radius * std::sqrt(std::max(0.0f, 1.0f - t * t)) * 0.78f;
        D2D1_POINT_2F a = D2D1::Point2F(cx + nx * offset - ux * half, cy + ny * offset - uy * half);
        D2D1_POINT_2F b = D2D1::Point2F(cx + nx * offset + ux * half, cy + ny * offset + uy * half);
        g_d2dContext->DrawLine(a, b, brush, std::max(0.45f, width * scale));
    }
}

void DrawSkinTextureLayer(ID2D1SolidColorBrush* brush, FLOAT cx, FLOAT cy, FLOAT innerRadius, FLOAT outerRadius, FLOAT scale) {
    static_cast<void>(innerRadius);
    const NativeSkinPreset* skin = CurrentSkin();
    NativeSkinLayerProfile profile = CurrentSkinLayerProfile();
    FLOAT intensity = CurrentSkinIntensityScale();
    if (!skin || !profile.textureLayerEnabled || intensity <= 0.0f) return;

    std::wstring kind = NormalizeTextureKind(profile.textureKind);
    FLOAT opacityBase = std::max(skin->material.grainOpacity, skin->material.highlightOpacity * 0.38f);
    FLOAT detailScale = profile.detailLevel >= 2 ? 1.0f : 0.55f;
    D2D1_COLOR_F lineColor = MaterialColor(skin->material.highlight, opacityBase * detailScale, intensity);
    D2D1_COLOR_F softColor = MaterialColor(skin->material.tint, std::max(0.035f, opacityBase * 0.55f) * detailScale, intensity);
    if (lineColor.a <= 0.001f && softColor.a <= 0.001f) return;

    int lineCount = profile.detailLevel >= 2 ? 13 : 6;
    int dotCount = profile.detailLevel >= 2 ? 18 : 7;

    if (kind == L"brushed-metal" || kind == L"polished-metal") {
        brush->SetColor(lineColor);
        DrawSkinTextureChords(brush, cx, cy, outerRadius * 0.96f, scale, lineCount, kind == L"polished-metal" ? -14.0f : 0.0f, 0.8f);
        if (profile.detailLevel >= 2) {
            brush->SetColor(MaterialColor(skin->material.rim, opacityBase * 0.42f, intensity));
            DrawSkinTextureChords(brush, cx, cy, outerRadius * 0.82f, scale, 4, 72.0f, 0.55f);
        }
        return;
    }

    if (kind == L"weave") {
        brush->SetColor(lineColor);
        DrawSkinTextureChords(brush, cx, cy, outerRadius * 0.90f, scale, lineCount, 35.0f, 0.65f);
        brush->SetColor(WithAlpha(lineColor, lineColor.a * 0.72f));
        DrawSkinTextureChords(brush, cx, cy, outerRadius * 0.90f, scale, lineCount, -35.0f, 0.55f);
        return;
    }

    if (kind == L"fiber") {
        brush->SetColor(lineColor);
        DrawSkinTextureChords(brush, cx, cy, outerRadius * 0.84f, scale, lineCount + 2, 18.0f, 0.5f);
        brush->SetColor(WithAlpha(lineColor, lineColor.a * 0.55f));
        DrawSkinTextureChords(brush, cx, cy, outerRadius * 0.72f, scale, std::max(3, lineCount / 2), -9.0f, 0.45f);
        return;
    }

    if (kind == L"liquid") {
        brush->SetColor(lineColor);
        for (int i = 0; i < (profile.detailLevel >= 2 ? 5 : 3); ++i) {
            FLOAT r = outerRadius * (0.48f + 0.10f * i);
            FLOAT dx = outerRadius * (0.05f * i - 0.10f);
            FLOAT dy = outerRadius * (0.035f * i - 0.07f);
            g_d2dContext->DrawEllipse(D2D1::Ellipse(D2D1::Point2F(cx + dx, cy + dy), r, r * (0.42f + 0.04f * i)), brush, std::max(0.55f, 0.8f * scale));
        }
        return;
    }

    if (kind == L"ceramic") {
        brush->SetColor(lineColor);
        g_d2dContext->DrawEllipse(D2D1::Ellipse(D2D1::Point2F(cx - outerRadius * 0.18f, cy - outerRadius * 0.24f), outerRadius * 0.36f, outerRadius * 0.17f), brush, std::max(0.8f, 1.2f * scale));
        if (profile.detailLevel >= 2) {
            brush->SetColor(WithAlpha(lineColor, lineColor.a * 0.52f));
            g_d2dContext->DrawEllipse(D2D1::Ellipse(D2D1::Point2F(cx + outerRadius * 0.22f, cy + outerRadius * 0.18f), outerRadius * 0.22f, outerRadius * 0.12f), brush, std::max(0.6f, 0.9f * scale));
        }
        return;
    }

    if (kind == L"mineral") {
        brush->SetColor(lineColor);
        DrawSkinTextureDots(brush, cx, cy, outerRadius * 0.88f, scale, dotCount, 1.35f);
        brush->SetColor(WithAlpha(lineColor, lineColor.a * 0.45f));
        DrawSkinTextureChords(brush, cx, cy, outerRadius * 0.72f, scale, std::max(3, lineCount / 2), 62.0f, 0.45f);
        return;
    }

    if (kind == L"cream" || kind == L"frosting") {
        brush->SetColor(softColor);
        int blobCount = profile.detailLevel >= 2 ? 8 : 4;
        for (int i = 0; i < blobCount; ++i) {
            FLOAT angle = static_cast<FLOAT>((i * 48.0f - 72.0f) * kPi / 180.0);
            FLOAT r = outerRadius * (0.23f + 0.04f * (i % 3));
            FLOAT distance = outerRadius * (0.42f + 0.05f * (i % 2));
            g_d2dContext->FillEllipse(
                D2D1::Ellipse(
                    D2D1::Point2F(cx + std::cos(angle) * distance, cy + std::sin(angle) * distance),
                    r,
                    r * 0.62f),
                brush);
        }
        return;
    }

    brush->SetColor(lineColor);
    DrawSkinTextureDots(brush, cx, cy, outerRadius * 0.86f, scale, dotCount, kind == L"matte-plastic" ? 1.0f : 1.15f);
    if (kind == L"noise" || kind == L"matte-plastic" || kind == L"frosted-glass") {
        brush->SetColor(WithAlpha(lineColor, lineColor.a * 0.45f));
        DrawSkinTextureChords(brush, cx, cy, outerRadius * 0.72f, scale, std::max(3, lineCount / 2), 25.0f, 0.45f);
    }
}

void DrawSkinRim(ID2D1SolidColorBrush* brush, FLOAT cx, FLOAT cy, FLOAT innerRadius, FLOAT outerRadius, FLOAT scale) {
    const NativeSkinPreset* skin = CurrentSkin();
    FLOAT intensity = CurrentSkinIntensityScale();
    if (!skin || intensity <= 0.0f || skin->material.rimOpacity <= 0.0f) return;

    D2D1_COLOR_F rim = MaterialColor(skin->material.rim, skin->material.rimOpacity, intensity);
    if (rim.a <= 0.001f) return;

    FLOAT width = std::max(0.5f, skin->material.rimWidth * scale);
    brush->SetColor(rim);
    g_d2dContext->DrawEllipse(
        D2D1::Ellipse(D2D1::Point2F(cx, cy), outerRadius + width * 0.8f, outerRadius + width * 0.8f),
        brush,
        width);

    D2D1_COLOR_F innerRim = WithAlpha(rim, rim.a * 0.48f);
    if (innerRim.a > 0.001f) {
        brush->SetColor(innerRim);
        g_d2dContext->DrawEllipse(
            D2D1::Ellipse(D2D1::Point2F(cx, cy), innerRadius, innerRadius),
            brush,
            std::max(0.5f, width * 0.7f));
    }
}

bool RenderOverlay() {
    if (!g_overlayWindow) return false;
    int width = g_overlayBounds.right - g_overlayBounds.left;
    int height = g_overlayBounds.bottom - g_overlayBounds.top;
    if (width <= 0 || height <= 0) return false;
    if (!EnsureRenderResources(width, height)) return false;

    ComPtr<IDXGISurface> surface;
    POINT updateOffset = {};
    HRESULT hr = g_dcompSurface->BeginDraw(
        nullptr,
        __uuidof(IDXGISurface),
        reinterpret_cast<void**>(surface.GetAddressOf()),
        &updateOffset);
    if (FAILED(hr)) return false;

    D2D1_BITMAP_PROPERTIES1 bitmapProperties = D2D1::BitmapProperties1(
        D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
        D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_PREMULTIPLIED),
        96.0f,
        96.0f);
    ComPtr<ID2D1Bitmap1> targetBitmap;
    hr = g_d2dContext->CreateBitmapFromDxgiSurface(surface.Get(), &bitmapProperties, targetBitmap.GetAddressOf());
    if (FAILED(hr)) {
        g_dcompSurface->EndDraw();
        return false;
    }

    g_d2dContext->SetTarget(targetBitmap.Get());
    g_d2dContext->BeginDraw();
    g_d2dContext->SetTransform(D2D1::Matrix3x2F::Translation(
        static_cast<FLOAT>(-updateOffset.x),
        static_cast<FLOAT>(-updateOffset.y)));
    g_d2dContext->Clear(D2D1::ColorF(0.0f, 0.0f, 0.0f, 0.0f));

    const NativeTheme& theme = CurrentTheme();
    FLOAT scale = CurrentWheelScale();
    FLOAT cx = width / 2.0f;
    FLOAT cy = height / 2.0f;
    FLOAT outerRadius = theme.outerRadius * scale;
    FLOAT innerRadius = theme.centerRadius * scale;
    FLOAT activeGrowthScale = CurrentActiveSegmentGrowthScale();
    FLOAT selectedOuterGrowth = theme.selectedOuterGrowth * scale * activeGrowthScale;
    FLOAT selectedInnerGrowth = theme.selectedInnerGrowth * scale * activeGrowthScale;

    ComPtr<ID2D1SolidColorBrush> fillBrush;
    ComPtr<ID2D1SolidColorBrush> strokeBrush;
    ComPtr<ID2D1SolidColorBrush> textBrush;
    g_d2dContext->CreateSolidColorBrush(D2D1::ColorF(1.0f, 1.0f, 1.0f, 1.0f), fillBrush.GetAddressOf());
    g_d2dContext->CreateSolidColorBrush(D2D1::ColorF(1.0f, 1.0f, 1.0f, 0.28f), strokeBrush.GetAddressOf());
    g_d2dContext->CreateSolidColorBrush(TextColor(false), textBrush.GetAddressOf());

    DrawSkinShadow(fillBrush.Get(), cx, cy, outerRadius, scale);

    fillBrush->SetColor(CurrentBackdropColor());
    g_d2dContext->FillEllipse(
        D2D1::Ellipse(D2D1::Point2F(cx, cy), outerRadius + kOverlayPadding * 0.62f, outerRadius + kOverlayPadding * 0.62f),
        fillBrush.Get());
    DrawSkinSurface(fillBrush.Get(), cx, cy, outerRadius, scale);

    Wheel* wheel = CurrentWheel();
    int segmentCount = wheel ? static_cast<int>(wheel->segments.size()) : 0;
    if (wheel && segmentCount > 0) {
        EnsureSegmentActivationArray();
        FLOAT sweep = 360.0f / static_cast<FLOAT>(segmentCount);
        for (int i = 0; i < segmentCount; ++i) {
            FLOAT active = i < static_cast<int>(g_segmentActivation.size()) ? g_segmentActivation[static_cast<size_t>(i)] : 0.0f;
            FLOAT start = -90.0f + i * sweep;
            ComPtr<ID2D1PathGeometry> geometry;
            ComPtr<ID2D1GeometrySink> sink;
            if (SUCCEEDED(g_d2dFactory->CreatePathGeometry(geometry.GetAddressOf())) &&
                SUCCEEDED(geometry->Open(sink.GetAddressOf()))) {
                AddPieSegment(
                    sink.Get(),
                    cx,
                    cy,
                    innerRadius + selectedInnerGrowth * active,
                    outerRadius + selectedOuterGrowth * active,
                    start + theme.angularPadding,
                    sweep - theme.angularPadding * 2.0f);
                sink->Close();
                if (active > 0.01f) {
                    fillBrush->SetColor(WithAlpha(theme.activeSegment, 0.12f * active));
                    g_d2dContext->FillGeometry(geometry.Get(), fillBrush.Get());
                    strokeBrush->SetColor(WithAlpha(theme.activeSegment, 0.26f * active));
                    g_d2dContext->DrawGeometry(geometry.Get(), strokeBrush.Get(), 5.0f * active);
                }
                fillBrush->SetColor(MixColor(theme.segment, theme.activeSegment, active));
                strokeBrush->SetColor(D2D1::ColorF(1.0f, 1.0f, 1.0f, 0.22f + 0.16f * active));
                g_d2dContext->FillGeometry(geometry.Get(), fillBrush.Get());
                g_d2dContext->DrawGeometry(geometry.Get(), strokeBrush.Get(), 1.0f);
            }

            double mid = (start + sweep / 2.0) * kPi / 180.0;
            FLOAT textRadius = innerRadius + (outerRadius - innerRadius) * 0.5f + selectedOuterGrowth * 0.18f * active;
            FLOAT tx = cx + static_cast<FLOAT>(std::cos(mid) * textRadius);
            FLOAT ty = cy + static_cast<FLOAT>(std::sin(mid) * textRadius);
            std::wstring text = SegmentDisplayText(wheel->segments[static_cast<size_t>(i)], static_cast<size_t>(i));
            textBrush->SetColor(MixColor(theme.text, theme.activeText, active));
            FLOAT textHalfWidth = std::max(44.0f, 52.0f * scale);
            FLOAT textHalfHeight = std::max(22.0f, 26.0f * scale);
            D2D1_RECT_F textRect = D2D1::RectF(tx - textHalfWidth, ty - textHalfHeight, tx + textHalfWidth, ty + textHalfHeight);
            IDWriteTextFormat* format = text.size() <= 2 ? g_shortTextFormat.Get() : g_iconTextFormat.Get();
            g_d2dContext->DrawTextW(
                text.c_str(),
                static_cast<UINT32>(text.size()),
                format,
                textRect,
                textBrush.Get(),
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
        }
    }

    DrawSkinTextureLayer(fillBrush.Get(), cx, cy, innerRadius, outerRadius, scale);

    fillBrush->SetColor(theme.center);
    g_d2dContext->FillEllipse(D2D1::Ellipse(D2D1::Point2F(cx, cy), innerRadius, innerRadius), fillBrush.Get());
    strokeBrush->SetColor(D2D1::ColorF(1.0f, 1.0f, 1.0f, 0.30f));
    g_d2dContext->DrawEllipse(D2D1::Ellipse(D2D1::Point2F(cx, cy), innerRadius, innerRadius), strokeBrush.Get(), 1.0f);
    DrawSkinRim(strokeBrush.Get(), cx, cy, innerRadius, outerRadius, scale);

    std::wstring title = wheel ? wheel->name : L"No wheel";
    std::wstring body = L"Release to run";
    if (Action* action = CurrentAction()) {
        body = action->name.empty() ? L"Command" : action->name;
    } else if (g_selectedSegment >= 0) {
        body = L"Empty";
    } else {
        body = L"Move to select";
    }

    textBrush->SetColor(TextColor(false));
    FLOAT titleHalfWidth = std::max(76.0f, innerRadius * 0.84f);
    FLOAT bodyHalfWidth = std::max(82.0f, innerRadius * 0.92f);
    g_d2dContext->DrawTextW(
        title.c_str(),
        static_cast<UINT32>(title.size()),
        g_titleTextFormat.Get(),
        D2D1::RectF(cx - titleHalfWidth, cy - 40.0f * scale, cx + titleHalfWidth, cy - 8.0f * scale),
        textBrush.Get(),
        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
    g_d2dContext->DrawTextW(
        body.c_str(),
        static_cast<UINT32>(body.size()),
        g_bodyTextFormat.Get(),
        D2D1::RectF(cx - bodyHalfWidth, cy - 8.0f * scale, cx + bodyHalfWidth, cy + 40.0f * scale),
        textBrush.Get(),
        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);

    hr = g_d2dContext->EndDraw();
    g_d2dContext->SetTarget(nullptr);
    g_dcompSurface->EndDraw();
    if (SUCCEEDED(hr)) {
        g_dcompDevice->Commit();
    }
    return SUCCEEDED(hr);
}

bool TryGetCursorPosition(POINT& cursor, DWORD& win32Error) {
    SetLastError(ERROR_SUCCESS);
    if (GetCursorPos(&cursor)) {
        win32Error = ERROR_SUCCESS;
        return true;
    }
    win32Error = GetLastError();
    return false;
}

ActiveMonitorSelection SelectActiveMonitor() {
    ActiveMonitorSelection selection;
    selection.cursorAvailable = TryGetCursorPosition(selection.cursor, selection.cursorWin32Error);
    if (selection.cursorAvailable) {
        HMONITOR cursorMonitor = MonitorFromPoint(selection.cursor, MONITOR_DEFAULTTONULL);
        if (cursorMonitor) {
            selection.monitor = cursorMonitor;
            selection.source = L"cursor";
            return selection;
        }
    }

    HWND foreground = GetForegroundWindow();
    if (foreground && foreground != g_overlayWindow && foreground != g_messageWindow) {
        selection.monitor = MonitorFromWindow(foreground, MONITOR_DEFAULTTONEAREST);
        if (selection.monitor) {
            selection.source = L"foreground";
            return selection;
        }
    }

    if (selection.cursorAvailable) {
        selection.monitor = MonitorFromPoint(selection.cursor, MONITOR_DEFAULTTONEAREST);
        selection.source = L"cursor-nearest";
    } else {
        POINT origin = {};
        selection.monitor = MonitorFromPoint(origin, MONITOR_DEFAULTTONEAREST);
        selection.source = L"virtual-origin";
    }
    return selection;
}

HMONITOR ActiveMonitor() {
    return SelectActiveMonitor().monitor;
}

void SetOverlayBoundsToMonitorRect(const RECT& monitorRect) {
    int overlaySize = static_cast<int>(std::ceil(CurrentTheme().size * CurrentWheelScale())) + kOverlayPadding * 2;
    int monitorWidth = monitorRect.right - monitorRect.left;
    int monitorHeight = monitorRect.bottom - monitorRect.top;
    int centerX = monitorRect.left + monitorWidth / 2;
    int centerY = monitorRect.top + monitorHeight / 2;

    g_overlayBounds.left = centerX - overlaySize / 2;
    g_overlayBounds.top = centerY - overlaySize / 2;
    g_overlayBounds.right = g_overlayBounds.left + overlaySize;
    g_overlayBounds.bottom = g_overlayBounds.top + overlaySize;
}

RECT MonitorRectOrVirtualScreen(HMONITOR monitor) {
    MONITORINFO monitorInfo = {};
    monitorInfo.cbSize = sizeof(monitorInfo);
    if (monitor && GetMonitorInfoW(monitor, &monitorInfo)) {
        return monitorInfo.rcMonitor;
    }

    RECT virtualScreen = {};
    virtualScreen.left = GetSystemMetrics(SM_XVIRTUALSCREEN);
    virtualScreen.top = GetSystemMetrics(SM_YVIRTUALSCREEN);
    virtualScreen.right = virtualScreen.left + GetSystemMetrics(SM_CXVIRTUALSCREEN);
    virtualScreen.bottom = virtualScreen.top + GetSystemMetrics(SM_CYVIRTUALSCREEN);
    return virtualScreen;
}

void SetOverlayBoundsToActiveMonitorCenter() {
    SetOverlayBoundsToMonitorRect(MonitorRectOrVirtualScreen(ActiveMonitor()));
}

POINT OverlayCenterPoint() {
    POINT center = {};
    center.x = g_overlayBounds.left + (g_overlayBounds.right - g_overlayBounds.left) / 2;
    center.y = g_overlayBounds.top + (g_overlayBounds.bottom - g_overlayBounds.top) / 2;
    return center;
}

bool PointInRectInclusive(const RECT& rect, const POINT& point) {
    return point.x >= rect.left &&
        point.x <= rect.right &&
        point.y >= rect.top &&
        point.y <= rect.bottom;
}

PlacementReport ProbePlacement() {
    PlacementReport report;
    ActiveMonitorSelection selection = SelectActiveMonitor();
    report.cursor = selection.cursor;
    report.cursorAvailable = selection.cursorAvailable;
    report.cursorWin32Error = selection.cursorWin32Error;
    report.monitorSource = selection.source;
    report.monitor = MonitorRectOrVirtualScreen(selection.monitor);

    SetOverlayBoundsToMonitorRect(report.monitor);
    report.overlay = g_overlayBounds;
    report.overlayCenter = OverlayCenterPoint();
    report.centerWithinMonitor = PointInRectInclusive(report.monitor, report.overlayCenter);
    report.ok = report.centerWithinMonitor;
    return report;
}

void ShowOverlay() {
    SetWindowPos(
        g_overlayWindow,
        HWND_TOPMOST,
        g_overlayBounds.left,
        g_overlayBounds.top,
        g_overlayBounds.right - g_overlayBounds.left,
        g_overlayBounds.bottom - g_overlayBounds.top,
        SWP_NOACTIVATE | SWP_SHOWWINDOW);
    RenderOverlay();
    g_overlayDirty = false;
}

void HideOverlay() {
    ShowWindow(g_overlayWindow, SW_HIDE);
}

void LockCursor() {
    g_cursorLockReport = CursorLockReport{};
    g_cursorLockReport.requested = true;

    g_originalClipCaptured = GetClipCursor(&g_originalClipRect) == TRUE;
    g_cursorLockReport.originalClipAvailable = g_originalClipCaptured;
    g_cursorLockReport.originalClipWin32Error = g_originalClipCaptured ? ERROR_SUCCESS : GetLastError();

    g_originalCursorCaptured = GetCursorPos(&g_originalCursorPos) == TRUE;
    g_cursorLockReport.originalCursorAvailable = g_originalCursorCaptured;
    g_cursorLockReport.originalCursorWin32Error = g_originalCursorCaptured ? ERROR_SUCCESS : GetLastError();
    g_cursorLockReport.originalCursor = g_originalCursorPos;

    POINT pt = OverlayCenterPoint();
    g_cursorLockReport.lockPoint = pt;
    g_cursorLockReport.setCenterOk = SetCursorPos(pt.x, pt.y) == TRUE;
    g_cursorLockReport.setCenterWin32Error = g_cursorLockReport.setCenterOk ? ERROR_SUCCESS : GetLastError();

    RECT lockRect = { pt.x, pt.y, pt.x + 1, pt.y + 1 };
    g_cursorLockReport.clipLockOk = ClipCursor(&lockRect) == TRUE;
    g_cursorLockReport.clipLockWin32Error = g_cursorLockReport.clipLockOk ? ERROR_SUCCESS : GetLastError();

    if (g_blankCursor) {
        SetCursor(g_blankCursor);
        g_cursorLockReport.blankCursorSet = true;
        if (g_overlayWindow) {
            SendMessageW(
                g_overlayWindow,
                WM_SETCURSOR,
                reinterpret_cast<WPARAM>(g_overlayWindow),
                MAKELPARAM(HTCLIENT, WM_MOUSEMOVE));
        }
    }
    while (ShowCursor(FALSE) >= 0) {
        g_cursorLockReport.hideCursorCalls += 1;
        if (g_cursorLockReport.hideCursorCalls >= 16) break;
    }
    g_cursorLocked = g_originalCursorCaptured;
    g_ignoreRawInputUntil = GetTickCount() + 32;
}

void UnlockCursor() {
    g_cursorLockReport.unlockCalled = true;

    if (g_originalClipCaptured) {
        g_cursorLockReport.restoreClipOk = ClipCursor(&g_originalClipRect) == TRUE;
        g_cursorLockReport.restoreClipWin32Error = g_cursorLockReport.restoreClipOk ? ERROR_SUCCESS : GetLastError();
    } else {
        g_cursorLockReport.restoreClipOk = ClipCursor(nullptr) == TRUE;
        g_cursorLockReport.restoreClipWin32Error = g_cursorLockReport.restoreClipOk ? ERROR_SUCCESS : GetLastError();
    }

    if (g_cursorLocked && g_originalCursorCaptured) {
        for (int attempt = 0; attempt < 3; ++attempt) {
            g_cursorLockReport.restorePositionOk = SetCursorPos(g_originalCursorPos.x, g_originalCursorPos.y) == TRUE;
            g_cursorLockReport.restorePositionWin32Error = g_cursorLockReport.restorePositionOk ? ERROR_SUCCESS : GetLastError();
            Sleep(8);
            POINT after = {};
            g_cursorLockReport.cursorAfterRestoreAvailable = GetCursorPos(&after) == TRUE;
            g_cursorLockReport.cursorAfterRestoreWin32Error = g_cursorLockReport.cursorAfterRestoreAvailable ? ERROR_SUCCESS : GetLastError();
            g_cursorLockReport.cursorAfterRestore = after;
            g_cursorLockReport.cursorRestored =
                g_cursorLockReport.cursorAfterRestoreAvailable &&
                after.x == g_originalCursorPos.x &&
                after.y == g_originalCursorPos.y;
            if (g_cursorLockReport.cursorRestored) break;
        }
    }
    g_cursorLocked = false;
    g_originalClipCaptured = false;
    g_originalCursorCaptured = false;
    g_ignoreRawInputUntil = 0;
    while (ShowCursor(TRUE) < 0) {
        g_cursorLockReport.showCursorCalls += 1;
        if (g_cursorLockReport.showCursorCalls >= 16) break;
    }
    SetCursor(LoadCursorW(nullptr, IDC_ARROW));
}

void StartJoystickMode() {
    if (g_inJoystickMode) return;
    g_inJoystickMode = true;
    g_inputX = 0.0;
    g_inputY = 0.0;
    g_selectedSegment = -1;
    g_lastInputTick = GetTickCount();
    ResetSegmentActivation();
    g_overlayDirty = true;
    SetOverlayBoundsToActiveMonitorCenter();
    ShowOverlay();
    LockCursor();
    g_inputX = 0.0;
    g_inputY = 0.0;
    g_selectedSegment = -1;
    g_lastInputTick = GetTickCount();
    SetTimer(g_messageWindow, kDecayTimer, g_settings.inputTickMs, nullptr);
}

void EndJoystickMode(bool execute) {
    if (!g_inJoystickMode) return;
    Action* action = execute ? CurrentAction() : nullptr;
    g_inJoystickMode = false;
    KillTimer(g_messageWindow, kDecayTimer);
    HideOverlay();
    UnlockCursor();
    g_inputX = 0.0;
    g_inputY = 0.0;
    g_selectedSegment = -1;
    g_overlayDirty = false;
    if (action) ExecuteAction(action);
}

void ApplyRawMove(long dx, long dy) {
    double moveX = static_cast<double>(dx) * g_settings.inputSensitivity;
    double moveY = static_cast<double>(dy) * g_settings.inputSensitivity;
    double currentLength = std::sqrt(g_inputX * g_inputX + g_inputY * g_inputY);
    double moveLength = std::sqrt(moveX * moveX + moveY * moveY);
    if (currentLength > g_settings.inputDeadzone && moveLength > 0.0) {
        double dot = (g_inputX * moveX + g_inputY * moveY) / (currentLength * moveLength);
        double damping = 1.0;
        if (dot < -0.15) {
            damping = g_settings.inputTurnDamping;
        } else if (dot < 0.35) {
            damping = g_settings.inputCrossDamping;
        }
        g_inputX *= damping;
        g_inputY *= damping;
    }

    g_inputX += moveX;
    g_inputY += moveY;
    double length = std::sqrt(g_inputX * g_inputX + g_inputY * g_inputY);
    if (length > g_settings.inputMaxRadius && length > 0.0) {
        double ratio = g_settings.inputMaxRadius / length;
        g_inputX *= ratio;
        g_inputY *= ratio;
    }
    g_lastInputTick = GetTickCount();
    UpdateSelection();
    g_overlayDirty = true;
}

void DecayInput() {
    if (!g_inJoystickMode) return;
    if (GetTickCount() - g_lastInputTick < g_settings.inputDecayDelayMs) return;
    double length = std::sqrt(g_inputX * g_inputX + g_inputY * g_inputY);
    if (length <= g_settings.inputSettleRadius) return;
    g_inputX *= g_settings.inputDecayFactor;
    g_inputY *= g_settings.inputDecayFactor;
    UpdateSelection();
    g_overlayDirty = true;
}

void UpdateSegmentAnimation() {
    if (!g_inJoystickMode) return;
    EnsureSegmentActivationArray();
    if (g_segmentActivation.empty()) return;

    DWORD now = GetTickCount();
    if (g_lastAnimationTick == 0) g_lastAnimationTick = now;
    DWORD elapsedMs = now - g_lastAnimationTick;
    g_lastAnimationTick = now;

    FLOAT durationMs = std::max(1.0f, CurrentAnimationDurationMs());
    FLOAT step = std::min(1.0f, static_cast<FLOAT>(elapsedMs) / durationMs);
    bool changed = false;
    for (size_t i = 0; i < g_segmentActivation.size(); ++i) {
        FLOAT target = static_cast<int>(i) == g_selectedSegment ? 1.0f : 0.0f;
        FLOAT current = g_segmentActivation[i];
        FLOAT next = current + (target - current) * step;
        if (std::fabs(next - target) < 0.015f) next = target;
        if (std::fabs(next - current) > 0.001f) {
            g_segmentActivation[i] = next;
            changed = true;
        }
    }
    if (changed) g_overlayDirty = true;
}

void TickOverlay() {
    DecayInput();
    UpdateSegmentAnimation();
    if (g_overlayDirty) {
        RenderOverlay();
        g_overlayDirty = false;
    }
}

bool ModifierDown() {
    return (GetAsyncKeyState(VK_CONTROL) & 0x8000) ||
        (GetAsyncKeyState(VK_SHIFT) & 0x8000) ||
        (GetAsyncKeyState(VK_MENU) & 0x8000);
}

LRESULT CALLBACK KeyboardProc(int code, WPARAM wParam, LPARAM lParam) {
    if (code == HC_ACTION) {
        auto* info = reinterpret_cast<KBDLLHOOKSTRUCT*>(lParam);
        bool keyDown = wParam == WM_KEYDOWN || wParam == WM_SYSKEYDOWN;
        bool keyUp = wParam == WM_KEYUP || wParam == WM_SYSKEYUP;

        if (g_inJoystickMode) {
            if (info->vkCode == VK_ESCAPE && keyDown) {
                EndJoystickMode(false);
                return 1;
            }
            if (info->vkCode == g_settings.triggerVk && keyUp) {
                g_triggerWasDown = false;
                EndJoystickMode(true);
                return 1;
            }
            return 1;
        }

        if (info->vkCode == g_settings.triggerVk && keyDown && !ModifierDown()) {
            if (!g_triggerWasDown) {
                g_triggerWasDown = true;
                StartJoystickMode();
            }
            return 1;
        }
        if (info->vkCode == g_settings.triggerVk && keyUp) {
            g_triggerWasDown = false;
        }
    }
    return CallNextHookEx(g_keyboardHook, code, wParam, lParam);
}

LRESULT CALLBACK MouseProc(int code, WPARAM wParam, LPARAM lParam) {
    if (code == HC_ACTION && g_inJoystickMode) {
        if (wParam == WM_MOUSEWHEEL) {
            auto* info = reinterpret_cast<MSLLHOOKSTRUCT*>(lParam);
            int delta = GET_WHEEL_DELTA_WPARAM(info->mouseData) > 0 ? -1 : 1;
            if (g_selectedSegment < 0) {
                CycleWheel(delta);
            } else {
                CycleSelectedItem(delta);
            }
        }
        return 1;
    }
    return CallNextHookEx(g_mouseHook, code, wParam, lParam);
}

void UninstallHooks() {
    if (g_keyboardHook) {
        UnhookWindowsHookEx(g_keyboardHook);
        g_keyboardHook = nullptr;
    }
    if (g_mouseHook) {
        UnhookWindowsHookEx(g_mouseHook);
        g_mouseHook = nullptr;
    }
}

HookProbeResult InstallHooksOnce() {
    HookProbeResult result;
    UninstallHooks();

    g_keyboardHook = SetWindowsHookExW(WH_KEYBOARD_LL, KeyboardProc, g_instance, 0);
    if (!g_keyboardHook) {
        result.hr = HRESULT_FROM_WIN32(GetLastError());
        result.stage = L"keyboardHook";
        return result;
    }
    result.keyboard = true;

    g_mouseHook = SetWindowsHookExW(WH_MOUSE_LL, MouseProc, g_instance, 0);
    if (!g_mouseHook) {
        result.hr = HRESULT_FROM_WIN32(GetLastError());
        result.stage = L"mouseHook";
        UninstallHooks();
        return result;
    }
    result.mouse = true;

    result.ok = true;
    result.hr = S_OK;
    result.stage = L"ok";
    return result;
}

bool InstallHooks() {
    HookProbeResult result = InstallHooksOnce();
    if (!result.ok) {
        UninstallHooks();
        return false;
    }
    return true;
}

HookProbeResult ProbeHooks() {
    HookProbeResult result = InstallHooksOnce();
    UninstallHooks();
    return result;
}

bool RegisterRawInput(HWND hwnd) {
    RAWINPUTDEVICE rid = {};
    rid.usUsagePage = 0x01;
    rid.usUsage = 0x02;
    rid.dwFlags = RIDEV_INPUTSINK;
    rid.hwndTarget = hwnd;
    return RegisterRawInputDevices(&rid, 1, sizeof(rid)) == TRUE;
}

void HandleRawInput(LPARAM lParam) {
    if (!g_inJoystickMode) return;
    if (g_ignoreRawInputUntil != 0 && GetTickCount() < g_ignoreRawInputUntil) return;
    UINT size = 0;
    GetRawInputData(reinterpret_cast<HRAWINPUT>(lParam), RID_INPUT, nullptr, &size, sizeof(RAWINPUTHEADER));
    if (size == 0) return;
    std::vector<BYTE> buffer(size);
    if (GetRawInputData(reinterpret_cast<HRAWINPUT>(lParam), RID_INPUT, buffer.data(), &size, sizeof(RAWINPUTHEADER)) != size) {
        return;
    }
    RAWINPUT* raw = reinterpret_cast<RAWINPUT*>(buffer.data());
    if (raw->header.dwType == RIM_TYPEMOUSE) {
        long dx = raw->data.mouse.lLastX;
        long dy = raw->data.mouse.lLastY;
        if (dx != 0 || dy != 0) ApplyRawMove(dx, dy);
    }
}

void AddTrayIcon(HWND hwnd) {
    ZeroMemory(&g_tray, sizeof(g_tray));
    g_tray.cbSize = sizeof(g_tray);
    g_tray.hWnd = hwnd;
    g_tray.uID = 1;
    g_tray.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    g_tray.uCallbackMessage = kTrayMessage;
    g_tray.hIcon = LoadIconW(nullptr, IDI_APPLICATION);
    wcscpy_s(g_tray.szTip, L"Radial Native");
    if (Shell_NotifyIconW(NIM_ADD, &g_tray)) {
        g_tray.uVersion = NOTIFYICON_VERSION_4;
        Shell_NotifyIconW(NIM_SETVERSION, &g_tray);
    }
}

void RemoveTrayIcon() {
    if (g_tray.cbSize != 0) Shell_NotifyIconW(NIM_DELETE, &g_tray);
}

void ShowTrayMenu(HWND hwnd) {
    HMENU menu = CreatePopupMenu();
    AppendMenuW(menu, MF_STRING, kTrayExitCommand, L"Exit");
    POINT pt = {};
    GetCursorPos(&pt);
    SetForegroundWindow(hwnd);
    UINT command = TrackPopupMenu(
        menu,
        TPM_RIGHTBUTTON | TPM_NONOTIFY | TPM_RETURNCMD,
        pt.x,
        pt.y,
        0,
        hwnd,
        nullptr);
    if (command == kTrayExitCommand) {
        PostQuitMessage(0);
    }
    DestroyMenu(menu);
}

LRESULT CALLBACK MessageWndProc(HWND hwnd, UINT msg, WPARAM wParam, LPARAM lParam) {
    switch (msg) {
    case WM_INPUT:
        HandleRawInput(lParam);
        return 0;
    case WM_TIMER:
        if (wParam == kDecayTimer) TickOverlay();
        return 0;
    case WM_COMMAND:
        if (LOWORD(wParam) == kTrayExitCommand) {
            PostQuitMessage(0);
            return 0;
        }
        break;
    case kShutdownMessage:
        PostQuitMessage(0);
        return 0;
    case kTrayMessage:
        if (LOWORD(lParam) == WM_RBUTTONUP ||
            LOWORD(lParam) == WM_LBUTTONUP ||
            LOWORD(lParam) == WM_CONTEXTMENU ||
            lParam == NIN_SELECT ||
            lParam == NIN_KEYSELECT) {
            ShowTrayMenu(hwnd);
            return 0;
        }
        break;
    case WM_DESTROY:
        PostQuitMessage(0);
        return 0;
    default:
        break;
    }
    return DefWindowProcW(hwnd, msg, wParam, lParam);
}

LRESULT CALLBACK OverlayWndProc(HWND hwnd, UINT msg, WPARAM wParam, LPARAM lParam) {
    if (msg == WM_SETCURSOR && g_inJoystickMode && g_blankCursor) {
        SetCursor(g_blankCursor);
        return TRUE;
    }
    return DefWindowProcW(hwnd, msg, wParam, lParam);
}

bool CreateWindows() {
    WNDCLASSW messageClass = {};
    messageClass.lpfnWndProc = MessageWndProc;
    messageClass.hInstance = g_instance;
    messageClass.lpszClassName = kMessageClass;
    if (!RegisterClassW(&messageClass)) return false;

    WNDCLASSW overlayClass = {};
    overlayClass.lpfnWndProc = OverlayWndProc;
    overlayClass.hInstance = g_instance;
    overlayClass.lpszClassName = kOverlayClass;
    overlayClass.hCursor = g_blankCursor ? g_blankCursor : LoadCursorW(nullptr, IDC_ARROW);
    if (!RegisterClassW(&overlayClass)) return false;

    g_messageWindow = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        kMessageClass,
        L"RadialNativeMessage",
        WS_POPUP,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        1,
        1,
        nullptr,
        nullptr,
        g_instance,
        nullptr);
    if (!g_messageWindow) return false;

    SetOverlayBoundsToActiveMonitorCenter();
    g_overlayWindow = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP,
        kOverlayClass,
        L"RadialNativeOverlay",
        WS_POPUP,
        g_overlayBounds.left,
        g_overlayBounds.top,
        g_overlayBounds.right - g_overlayBounds.left,
        g_overlayBounds.bottom - g_overlayBounds.top,
        nullptr,
        nullptr,
        g_instance,
        nullptr);
    if (!g_overlayWindow) return false;

    return true;
}

void ReleaseRenderResources() {
    g_dcompSurface.Reset();
    g_dcompVisual.Reset();
    g_dcompTarget.Reset();
    g_dcompDevice.Reset();
    g_bodyTextFormat.Reset();
    g_titleTextFormat.Reset();
    g_shortTextFormat.Reset();
    g_iconTextFormat.Reset();
    g_dwriteFactory.Reset();
    g_d2dContext.Reset();
    g_d2dDevice.Reset();
    g_d2dFactory.Reset();
    g_dxgiDevice.Reset();
    g_d3dDevice.Reset();
    g_overlayPixelWidth = 0;
    g_overlayPixelHeight = 0;
}

void DestroyWindowsForProbe() {
    if (g_overlayWindow) {
        DestroyWindow(g_overlayWindow);
        g_overlayWindow = nullptr;
    }
    if (g_messageWindow) {
        DestroyWindow(g_messageWindow);
        g_messageWindow = nullptr;
    }
}

RuntimeSmokeResult ProbeRuntimeSmoke() {
    RuntimeSmokeResult result;

    auto fail = [&](HRESULT hr, const wchar_t* stage) {
        ReleaseRenderResources();
        DestroyWindowsForProbe();
        result.ok = false;
        result.hr = hr;
        result.stage = stage;
        return result;
    };

    if (!CreateWindows()) {
        return fail(HRESULT_FROM_WIN32(GetLastError()), L"createWindows");
    }
    result.windows = true;
    result.overlayWidth = g_overlayBounds.right - g_overlayBounds.left;
    result.overlayHeight = g_overlayBounds.bottom - g_overlayBounds.top;

    if (!RegisterRawInput(g_messageWindow)) {
        return fail(HRESULT_FROM_WIN32(GetLastError()), L"rawInput");
    }
    result.rawInput = true;

    if (!EnsureRenderResources(result.overlayWidth, result.overlayHeight)) {
        return fail(E_FAIL, L"renderResources");
    }
    result.renderResources = true;

    ResetSegmentActivation();
    g_selectedSegment = -1;
    g_currentWheel = 0;
    if (!RenderOverlay()) {
        return fail(E_FAIL, L"renderFrame");
    }
    result.renderFrame = true;

    ReleaseRenderResources();
    DestroyWindowsForProbe();

    result.ok = true;
    result.hr = S_OK;
    result.stage = L"ok";
    return result;
}

int MessageLoop() {
    MSG msg = {};
    HANDLE handles[1] = { g_shutdownEvent };
    DWORD handleCount = g_shutdownEvent ? 1u : 0u;

    while (true) {
        DWORD waitResult = MsgWaitForMultipleObjects(
            handleCount,
            handleCount > 0 ? handles : nullptr,
            FALSE,
            INFINITE,
            QS_ALLINPUT);

        if (handleCount > 0 && waitResult == WAIT_OBJECT_0) {
            return 0;
        }

        if (waitResult == WAIT_OBJECT_0 + handleCount) {
            while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) {
                if (msg.message == WM_QUIT) {
                    return static_cast<int>(msg.wParam);
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            continue;
        }

        if (waitResult == WAIT_FAILED) {
            return 1;
        }
    }
}

std::vector<std::wstring> CommandLineArguments() {
    int argc = 0;
    LPWSTR* argv = CommandLineToArgvW(GetCommandLineW(), &argc);
    if (!argv) return {};

    std::vector<std::wstring> args;
    args.reserve(static_cast<size_t>(argc));
    for (int i = 0; i < argc; ++i) {
        args.emplace_back(argv[i]);
    }
    LocalFree(argv);
    return args;
}

std::optional<std::filesystem::path> StatusFileFromArguments(const std::vector<std::wstring>& args) {
    for (size_t i = 1; i < args.size(); ++i) {
        if ((args[i] == L"--status-file" || args[i] == L"/status-file") && i + 1 < args.size()) {
            return std::filesystem::path(args[i + 1]);
        }
        constexpr wchar_t kEqualsPrefix[] = L"--status-file=";
        if (args[i].rfind(kEqualsPrefix, 0) == 0) {
            return std::filesystem::path(args[i].substr(std::wcslen(kEqualsPrefix)));
        }
    }
    return std::nullopt;
}

bool HasStatusRequest(const std::vector<std::wstring>& args) {
    for (size_t i = 1; i < args.size(); ++i) {
        if (args[i] == L"--status-json" || args[i] == L"/status-json" ||
            args[i] == L"--status-file" || args[i] == L"/status-file" ||
            args[i].rfind(L"--status-file=", 0) == 0) {
            return true;
        }
    }
    return false;
}

bool HasShutdownRequest(const std::vector<std::wstring>& args) {
    for (size_t i = 1; i < args.size(); ++i) {
        if (args[i] == L"--shutdown" || args[i] == L"/shutdown") return true;
    }
    return false;
}

bool IsNativeActionTypeSupported(const std::wstring& type) {
    return type == L"COMMAND" ||
        type == L"ACTIVATE_OR_LAUNCH" ||
        type == L"OPEN_PATH" ||
        type == L"OPEN_URL" ||
        type == L"PASTE_TEXT" ||
        type == L"PASTE_IMAGE" ||
        type == L"CLIPBOARD_SAVE_SELECTION" ||
        type == L"CLIPBOARD_SAVE_CLIPBOARD" ||
        type == L"CLIPBOARD_CLEAR_SLOT";
}

bool IsNativeActionExecutable(const Action& action, std::wstring& reason) {
    if (!IsNativeActionTypeSupported(action.type)) {
        reason = L"unsupported action type";
        return false;
    }

    if (action.type == L"COMMAND") {
        if (!action.shortcut.empty()) return true;
        reason = L"missing shortcut";
        return false;
    }

    if (action.type == L"ACTIVATE_OR_LAUNCH") {
        if (!action.path.empty() || !action.shortcut.empty()) return true;
        reason = L"missing path or shortcut";
        return false;
    }

    if (action.type == L"OPEN_PATH") {
        if (!action.path.empty()) return true;
        reason = L"missing path";
        return false;
    }

    if (action.type == L"OPEN_URL") {
        if (!action.url.empty()) return true;
        reason = L"missing url";
        return false;
    }

    if (action.type == L"PASTE_TEXT") {
        if (!action.text.empty()) return true;
        reason = L"missing text";
        return false;
    }

    if (action.type == L"PASTE_IMAGE") {
        if (!action.imageDataUrl.empty() && CanDecodeImageDataUrl(action.imageDataUrl)) return true;
        if (!action.imageDataUrl.empty()) {
            reason = L"invalid or unsupported imageDataUrl";
            return false;
        }
        reason = L"missing imageDataUrl";
        return false;
    }

    if (action.type == L"CLIPBOARD_SAVE_SELECTION" ||
        action.type == L"CLIPBOARD_SAVE_CLIPBOARD" ||
        action.type == L"CLIPBOARD_CLEAR_SLOT") {
        return true;
    }

    reason = L"unsupported action type";
    return false;
}

void AddUniqueType(std::vector<std::wstring>& types, const std::wstring& type) {
    if (std::find(types.begin(), types.end(), type) == types.end()) {
        types.push_back(type);
    }
}

void AddUniqueInt(std::vector<int>& values, int value) {
    if (std::find(values.begin(), values.end(), value) == values.end()) {
        values.push_back(value);
    }
}

ActionCompatibilityResult AnalyzeActionCompatibility() {
    ActionCompatibilityResult result;

    for (const Wheel& wheel : g_config.wheels) {
        for (const Segment& segment : wheel.segments) {
            for (const Action& action : segment.items) {
                result.total += 1;
                std::wstring type = action.type.empty() ? L"(empty)" : action.type;
                std::wstring reason;
                if (IsNativeActionExecutable(action, reason)) {
                    result.supported += 1;
                    AddUniqueType(result.supportedTypes, type);
                    continue;
                }

                result.unsupported += 1;
                AddUniqueType(result.unsupportedTypes, type);
                result.unsupportedActions.push_back(UnsupportedActionReport{
                    wheel.name,
                    segment.label,
                    action.name,
                    type,
                    reason,
                });
            }
        }
    }

    result.ok = result.unsupported == 0;
    return result;
}

InputSimulationReport ProbeInputSimulation() {
    InputSimulationReport result;
    const Wheel* wheel = g_config.wheels.empty() ? nullptr : &g_config.wheels.front();
    result.segmentCount = wheel ? static_cast<int>(wheel->segments.size()) : 0;
    result.expectedSegments = result.segmentCount;
    result.deadzoneKeepsCenter =
        SelectionIndexForInputVector(0.0, 0.0, result.segmentCount) == -1 &&
        SelectionIndexForInputVector(g_settings.inputDeadzone * 0.5, 0.0, result.segmentCount) == -1;
    result.maxRadiusReachable = g_settings.inputMaxRadius > g_settings.inputDeadzone + 1.0;

    if (!wheel || wheel->segments.empty()) {
        result.ok = false;
        return result;
    }

    result.sampleRadius = std::min(
        g_settings.inputMaxRadius,
        std::max(g_settings.inputDeadzone + 8.0, g_settings.inputSettleRadius));
    if (result.sampleRadius <= g_settings.inputDeadzone) {
        result.sampleRadius = g_settings.inputDeadzone + 1.0;
    }

    double sweep = 360.0 / static_cast<double>(result.segmentCount);
    for (int i = 0; i < result.segmentCount; ++i) {
        double vectorAngle = (i * sweep + sweep * 0.5 - 90.0) * kPi / 180.0;
        double x = std::cos(vectorAngle) * result.sampleRadius;
        double y = std::sin(vectorAngle) * result.sampleRadius;
        int selected = SelectionIndexForInputVector(x, y, result.segmentCount);
        if (selected >= 0) {
            AddUniqueInt(result.visited, selected);
        }
    }

    std::sort(result.visited.begin(), result.visited.end());
    result.visitedSegments = static_cast<int>(result.visited.size());
    result.ok = result.deadzoneKeepsCenter &&
        result.maxRadiusReachable &&
        result.visitedSegments == result.expectedSegments;
    return result;
}

std::wstring ProcessImagePath(DWORD processId) {
    HANDLE process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, processId);
    if (!process) return {};

    std::wstring path(MAX_PATH, L'\0');
    DWORD size = static_cast<DWORD>(path.size());
    BOOL ok = QueryFullProcessImageNameW(process, 0, path.data(), &size);
    while (!ok && GetLastError() == ERROR_INSUFFICIENT_BUFFER) {
        path.resize(path.size() * 2);
        size = static_cast<DWORD>(path.size());
        ok = QueryFullProcessImageNameW(process, 0, path.data(), &size);
    }
    CloseHandle(process);

    if (!ok) return {};
    if (size == 0 || size > path.size()) return {};
    path.resize(size);
    return path;
}

struct ShutdownSearch {
    std::filesystem::path targetPath;
    std::vector<HWND> windows;
};

BOOL CALLBACK CollectShutdownWindows(HWND hwnd, LPARAM lParam) {
    wchar_t className[128] = {};
    if (GetClassNameW(hwnd, className, ARRAYSIZE(className)) == 0) return TRUE;
    if (std::wcscmp(className, kMessageClass) != 0) return TRUE;

    DWORD processId = 0;
    GetWindowThreadProcessId(hwnd, &processId);
    if (processId == 0) return TRUE;

    auto* search = reinterpret_cast<ShutdownSearch*>(lParam);
    std::filesystem::path processPath(ProcessImagePath(processId));
    if (processPath.empty()) return TRUE;

    std::error_code ec;
    std::filesystem::path normalizedProcessPath = std::filesystem::weakly_canonical(processPath, ec);
    if (ec) normalizedProcessPath = processPath;
    std::filesystem::path normalizedTargetPath = std::filesystem::weakly_canonical(search->targetPath, ec);
    if (ec) normalizedTargetPath = search->targetPath;

    if (_wcsicmp(normalizedProcessPath.wstring().c_str(), normalizedTargetPath.wstring().c_str()) == 0) {
        search->windows.push_back(hwnd);
    }
    return TRUE;
}

int RunShutdownCommand() {
    ShutdownSearch search;
    search.targetPath = ExePath();
    if (search.targetPath.empty()) return 2;

    bool signaledEvent = false;
    std::wstring eventName = ShutdownEventNameForPath(search.targetPath);
    HANDLE shutdownEvent = OpenEventW(EVENT_MODIFY_STATE, FALSE, eventName.c_str());
    if (shutdownEvent) {
        signaledEvent = SetEvent(shutdownEvent) == TRUE;
        CloseHandle(shutdownEvent);
    }

    EnumWindows(CollectShutdownWindows, reinterpret_cast<LPARAM>(&search));
    for (HWND hwnd : search.windows) {
        PostMessageW(hwnd, kShutdownMessage, 0, 0);
    }
    return (signaledEvent || !search.windows.empty()) ? 0 : 0;
}

DWORD ClampPreviewDuration(unsigned long value) {
    if (value < 250) return 250;
    if (value > 10000) return 10000;
    return static_cast<DWORD>(value);
}

DWORD ParsePreviewDurationValue(const std::wstring& value, DWORD fallback) {
    if (value.empty()) return fallback;
    wchar_t* end = nullptr;
    unsigned long parsed = std::wcstoul(value.c_str(), &end, 10);
    if (end == value.c_str() || (end && *end != L'\0')) return fallback;
    return ClampPreviewDuration(parsed);
}

std::optional<DWORD> PreviewDurationFromArguments(const std::vector<std::wstring>& args) {
    constexpr DWORD kDefaultPreviewDurationMs = 2500;
    for (size_t i = 1; i < args.size(); ++i) {
        if (args[i] == L"--preview" || args[i] == L"/preview") {
            return kDefaultPreviewDurationMs;
        }
        if ((args[i] == L"--preview-ms" || args[i] == L"/preview-ms") && i + 1 < args.size()) {
            return ParsePreviewDurationValue(args[i + 1], kDefaultPreviewDurationMs);
        }
        constexpr wchar_t kEqualsPrefix[] = L"--preview-ms=";
        if (args[i].rfind(kEqualsPrefix, 0) == 0) {
            return ParsePreviewDurationValue(args[i].substr(std::wcslen(kEqualsPrefix)), kDefaultPreviewDurationMs);
        }
    }
    return std::nullopt;
}

bool HasPreviewCursorLockRequest(const std::vector<std::wstring>& args) {
    for (size_t i = 1; i < args.size(); ++i) {
        if (args[i] == L"--preview-lock-cursor" || args[i] == L"/preview-lock-cursor") return true;
    }
    return false;
}

std::optional<std::filesystem::path> PreviewReportFileFromArguments(const std::vector<std::wstring>& args) {
    for (size_t i = 1; i < args.size(); ++i) {
        if ((args[i] == L"--preview-report" || args[i] == L"/preview-report") && i + 1 < args.size()) {
            return std::filesystem::path(args[i + 1]);
        }
        constexpr wchar_t kEqualsPrefix[] = L"--preview-report=";
        if (args[i].rfind(kEqualsPrefix, 0) == 0) {
            return std::filesystem::path(args[i].substr(std::wcslen(kEqualsPrefix)));
        }
    }
    return std::nullopt;
}

int RunPreviewCommand(DWORD durationMs, bool lockCursor, const std::optional<std::filesystem::path>& reportFile) {
    if (!CreateWindows()) return 1;

    g_inJoystickMode = true;
    g_currentWheel = 0;
    g_selectedSegment = CurrentWheel() && !CurrentWheel()->segments.empty() ? 0 : -1;
    ResetSegmentActivation();
    EnsureSegmentActivationArray();
    if (g_selectedSegment >= 0 && g_selectedSegment < static_cast<int>(g_segmentActivation.size())) {
        g_segmentActivation[static_cast<size_t>(g_selectedSegment)] = 1.0f;
    }

    ShowOverlay();
    if (lockCursor) {
        LockCursor();
    }

    DWORD startedAt = GetTickCount();
    MSG msg = {};
    while (GetTickCount() - startedAt < durationMs) {
        while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) {
                startedAt = GetTickCount() - durationMs;
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        Sleep(16);
    }

    g_inJoystickMode = false;
    HideOverlay();
    if (lockCursor) {
        UnlockCursor();
    }
    if (reportFile) {
        WriteFileBytes(*reportFile, JsonCursorLockReport(g_cursorLockReport));
    }
    ReleaseRenderResources();
    DestroyWindowsForProbe();
    return 0;
}

std::string BuildStatusJson(bool themeLoaded, bool settingsLoaded, bool configLoaded) {
    auto userConfigPath = FindFilePath(L"user-config.json");
    auto themeConfigPath = FindFilePath(L"theme-config.json");
    auto appSettingsPath = FindFilePath(L"app-settings.json");
    auto configDir = EnvironmentDirectory(L"RADIAL_CONFIG_DIR");
    RenderProbeResult renderProbe = ProbeRenderBackend();
    RuntimeSmokeResult runtimeSmoke = ProbeRuntimeSmoke();
    HookProbeResult hookProbe = ProbeHooks();
    ActionCompatibilityResult actionCompatibility = AnalyzeActionCompatibility();
    PlacementReport placement = ProbePlacement();
    bool pasteImageSupported = ProbePasteImageSupport();
    InputSimulationReport inputSimulation = ProbeInputSimulation();
    const NativeSkinPreset* currentSkin = CurrentSkin();
    const NativeSkinMaterial* skinMaterial = currentSkin ? &currentSkin->material : nullptr;
    FLOAT skinIntensity = CurrentSkinIntensityScale();
    NativeSkinLayerProfile skinLayerProfile = CurrentSkinLayerProfile();
    int clipboardWheelCount = 0;
    int clipboardSlotCount = 0;
    int clipboardSavedSlotCount = 0;
    for (const Wheel& wheel : g_config.wheels) {
        if (!IsClipboardWheel(wheel)) continue;
        clipboardWheelCount += 1;
        clipboardSlotCount += static_cast<int>(wheel.segments.size());
        for (const Segment& segment : wheel.segments) {
            if (!segment.items.empty()) clipboardSavedSlotCount += 1;
        }
    }

    std::ostringstream json;
    json << "{\n";
    json << "  \"ok\": " << (themeLoaded && configLoaded && renderProbe.ok && runtimeSmoke.ok && hookProbe.ok && actionCompatibility.ok && placement.ok && inputSimulation.ok ? "true" : "false") << ",\n";
    json << "  \"exeDirectory\": " << JsonStringValue(ExeDirectory()) << ",\n";
    json << "  \"radialConfigDir\": " << JsonNullablePath(configDir) << ",\n";
    json << "  \"userConfigPath\": " << JsonNullablePath(userConfigPath) << ",\n";
    json << "  \"themeConfigPath\": " << JsonNullablePath(themeConfigPath) << ",\n";
    json << "  \"appSettingsPath\": " << JsonNullablePath(appSettingsPath) << ",\n";
    json << "  \"userConfigLoaded\": " << (configLoaded ? "true" : "false") << ",\n";
    json << "  \"themeConfigLoaded\": " << (themeLoaded ? "true" : "false") << ",\n";
    json << "  \"appSettingsLoaded\": " << (settingsLoaded ? "true" : "false") << ",\n";
    json << "  \"wheelCount\": " << g_config.wheels.size() << ",\n";
    json << "  \"clipboardWheelCount\": " << clipboardWheelCount << ",\n";
    json << "  \"clipboardSlotCount\": " << clipboardSlotCount << ",\n";
    json << "  \"clipboardSavedSlotCount\": " << clipboardSavedSlotCount << ",\n";
    json << "  \"clipboardDynamicActionsSupported\": true,\n";
    json << "  \"themePresetCount\": " << g_themeConfig.presets.size() << ",\n";
    json << "  \"defaultThemeId\": " << JsonStringValue(g_themeConfig.defaultPresetId) << ",\n";
    json << "  \"skinPresetCount\": " << g_themeConfig.skinPresets.size() << ",\n";
    json << "  \"defaultSkinId\": " << JsonStringValue(g_themeConfig.defaultSkinId) << ",\n";
    json << "  \"activeSkinId\": " << JsonStringValue(currentSkin ? currentSkin->id : L"") << ",\n";
    json << "  \"activeSkinTextureKind\": " << JsonStringValue(skinLayerProfile.textureKind) << ",\n";
    json << "  \"imageTextureSupported\": false,\n";
    json << "  \"imageTextureFallback\": " << (skinLayerProfile.imageTextureFallback ? "true" : "false") << ",\n";
    json << "  \"triggerVk\": " << g_settings.triggerVk << ",\n";
    json << "  \"wheelScale\": " << CurrentWheelScale() << ",\n";
    json << "  \"activeSegmentGrowthScale\": " << CurrentActiveSegmentGrowthScale() << ",\n";
    json << "  \"performanceMode\": " << JsonStringValue(g_settings.performanceMode) << ",\n";
    json << "  \"skinEffects\": {\n";
    json << "    \"available\": " << (skinMaterial ? "true" : "false") << ",\n";
    json << "    \"lowCostApproximation\": true,\n";
    json << "    \"imageTextureSupported\": false,\n";
    json << "    \"imageTextureFallback\": " << (skinLayerProfile.imageTextureFallback ? "true" : "false") << ",\n";
    json << "    \"textureKind\": " << JsonStringValue(skinLayerProfile.textureKind) << ",\n";
    json << "    \"detailLevel\": " << skinLayerProfile.detailLevel << ",\n";
    json << "    \"tintEnabled\": " << (skinLayerProfile.tintEnabled ? "true" : "false") << ",\n";
    json << "    \"shadowEnabled\": " << (skinLayerProfile.shadowEnabled ? "true" : "false") << ",\n";
    json << "    \"rimEnabled\": " << (skinLayerProfile.rimEnabled ? "true" : "false") << ",\n";
    json << "    \"highlightEnabled\": " << (skinLayerProfile.highlightEnabled ? "true" : "false") << ",\n";
    json << "    \"textureLayerEnabled\": " << (skinLayerProfile.textureLayerEnabled ? "true" : "false") << ",\n";
    json << "    \"intensityScale\": " << skinIntensity << ",\n";
    json << "    \"tintOpacity\": " << (skinMaterial ? skinMaterial->tintOpacity : 0.0f) << ",\n";
    json << "    \"grainOpacity\": " << (skinMaterial ? skinMaterial->grainOpacity : 0.0f) << ",\n";
    json << "    \"rimOpacity\": " << (skinMaterial ? skinMaterial->rimOpacity : 0.0f) << ",\n";
    json << "    \"rimWidth\": " << (skinMaterial ? skinMaterial->rimWidth : 0.0f) << ",\n";
    json << "    \"highlightOpacity\": " << (skinMaterial ? skinMaterial->highlightOpacity : 0.0f) << ",\n";
    json << "    \"shadowOpacity\": " << (skinMaterial ? skinMaterial->shadowOpacity : 0.0f) << ",\n";
    json << "    \"shadowBlur\": " << (skinMaterial ? skinMaterial->shadowBlur : 0.0f) << ",\n";
    json << "    \"shimmerOpacity\": " << (skinMaterial ? skinMaterial->shimmerOpacity : 0.0f) << "\n";
    json << "  },\n";
    json << "  \"inputProfile\": {\n";
    json << "    \"sensitivity\": " << g_settings.inputSensitivity << ",\n";
    json << "    \"deadzone\": " << g_settings.inputDeadzone << ",\n";
    json << "    \"settleRadius\": " << g_settings.inputSettleRadius << ",\n";
    json << "    \"maxRadius\": " << g_settings.inputMaxRadius << ",\n";
    json << "    \"turnDamping\": " << g_settings.inputTurnDamping << ",\n";
    json << "    \"crossDamping\": " << g_settings.inputCrossDamping << ",\n";
    json << "    \"tickMs\": " << g_settings.inputTickMs << ",\n";
    json << "    \"decayDelayMs\": " << g_settings.inputDecayDelayMs << ",\n";
    json << "    \"decayFactor\": " << g_settings.inputDecayFactor << "\n";
    json << "  },\n";
    json << "  \"inputSimulation\": {\n";
    json << "    \"ok\": " << (inputSimulation.ok ? "true" : "false") << ",\n";
    json << "    \"segmentCount\": " << inputSimulation.segmentCount << ",\n";
    json << "    \"expectedSegments\": " << inputSimulation.expectedSegments << ",\n";
    json << "    \"visitedSegments\": " << inputSimulation.visitedSegments << ",\n";
    json << "    \"deadzoneKeepsCenter\": " << (inputSimulation.deadzoneKeepsCenter ? "true" : "false") << ",\n";
    json << "    \"maxRadiusReachable\": " << (inputSimulation.maxRadiusReachable ? "true" : "false") << ",\n";
    json << "    \"sampleRadius\": " << inputSimulation.sampleRadius << ",\n";
    json << "    \"visited\": " << JsonIntArray(inputSimulation.visited) << "\n";
    json << "  },\n";
    json << "  \"dpiAwareness\": {\n";
    json << "    \"ok\": " << (g_dpiAwareness.ok ? "true" : "false") << ",\n";
    json << "    \"mode\": " << JsonStringValue(g_dpiAwareness.mode) << ",\n";
    json << "    \"hresult\": " << JsonStringValue(HResultHex(g_dpiAwareness.hr)) << "\n";
    json << "  },\n";
    json << "  \"renderBackend\": {\n";
    json << "    \"ok\": " << (renderProbe.ok ? "true" : "false") << ",\n";
    json << "    \"d3d11\": " << (renderProbe.d3d11 ? "true" : "false") << ",\n";
    json << "    \"usedWarp\": " << (renderProbe.usedWarp ? "true" : "false") << ",\n";
    json << "    \"dxgi\": " << (renderProbe.dxgi ? "true" : "false") << ",\n";
    json << "    \"direct2d\": " << (renderProbe.direct2d ? "true" : "false") << ",\n";
    json << "    \"directWrite\": " << (renderProbe.directWrite ? "true" : "false") << ",\n";
    json << "    \"directComposition\": " << (renderProbe.directComposition ? "true" : "false") << ",\n";
    json << "    \"compositionTarget\": " << (renderProbe.compositionTarget ? "true" : "false") << ",\n";
    json << "    \"compositionSurface\": " << (renderProbe.compositionSurface ? "true" : "false") << ",\n";
    json << "    \"draw\": " << (renderProbe.draw ? "true" : "false") << ",\n";
    json << "    \"stage\": " << JsonStringValue(renderProbe.stage) << ",\n";
    json << "    \"hresult\": " << JsonStringValue(HResultHex(renderProbe.hr)) << "\n";
    json << "  },\n";
    json << "  \"runtimeSmoke\": {\n";
    json << "    \"ok\": " << (runtimeSmoke.ok ? "true" : "false") << ",\n";
    json << "    \"windows\": " << (runtimeSmoke.windows ? "true" : "false") << ",\n";
    json << "    \"rawInput\": " << (runtimeSmoke.rawInput ? "true" : "false") << ",\n";
    json << "    \"renderResources\": " << (runtimeSmoke.renderResources ? "true" : "false") << ",\n";
    json << "    \"renderFrame\": " << (runtimeSmoke.renderFrame ? "true" : "false") << ",\n";
    json << "    \"overlayWidth\": " << runtimeSmoke.overlayWidth << ",\n";
    json << "    \"overlayHeight\": " << runtimeSmoke.overlayHeight << ",\n";
    json << "    \"stage\": " << JsonStringValue(runtimeSmoke.stage) << ",\n";
    json << "    \"hresult\": " << JsonStringValue(HResultHex(runtimeSmoke.hr)) << "\n";
    json << "  },\n";
    json << "  \"placement\": {\n";
    json << "    \"ok\": " << (placement.ok ? "true" : "false") << ",\n";
    json << "    \"cursor\": " << JsonPoint(placement.cursor) << ",\n";
    json << "    \"cursorAvailable\": " << (placement.cursorAvailable ? "true" : "false") << ",\n";
    json << "    \"cursorWin32Error\": " << placement.cursorWin32Error << ",\n";
    json << "    \"monitorSource\": " << JsonStringValue(placement.monitorSource) << ",\n";
    json << "    \"monitor\": " << JsonRect(placement.monitor) << ",\n";
    json << "    \"overlay\": " << JsonRect(placement.overlay) << ",\n";
    json << "    \"overlayCenter\": " << JsonPoint(placement.overlayCenter) << ",\n";
    json << "    \"centerWithinMonitor\": " << (placement.centerWithinMonitor ? "true" : "false") << "\n";
    json << "  },\n";
    json << "  \"hookProbe\": {\n";
    json << "    \"ok\": " << (hookProbe.ok ? "true" : "false") << ",\n";
    json << "    \"keyboard\": " << (hookProbe.keyboard ? "true" : "false") << ",\n";
    json << "    \"mouse\": " << (hookProbe.mouse ? "true" : "false") << ",\n";
    json << "    \"stage\": " << JsonStringValue(hookProbe.stage) << ",\n";
    json << "    \"hresult\": " << JsonStringValue(HResultHex(hookProbe.hr)) << "\n";
    json << "  },\n";
    json << "  \"actionCompatibility\": {\n";
    json << "    \"ok\": " << (actionCompatibility.ok ? "true" : "false") << ",\n";
    json << "    \"total\": " << actionCompatibility.total << ",\n";
    json << "    \"supported\": " << actionCompatibility.supported << ",\n";
    json << "    \"unsupported\": " << actionCompatibility.unsupported << ",\n";
    json << "    \"supportedTypes\": " << JsonStringArray(actionCompatibility.supportedTypes) << ",\n";
    json << "    \"unsupportedTypes\": " << JsonStringArray(actionCompatibility.unsupportedTypes) << ",\n";
    json << "    \"unsupportedActions\": " << JsonUnsupportedActions(actionCompatibility.unsupportedActions) << "\n";
    json << "  },\n";
    json << "  \"pasteTextSupported\": true,\n";
    json << "  \"pasteImageSupported\": " << (pasteImageSupported ? "true" : "false") << "\n";
    json << "}\n";
    return json.str();
}

int RunStatusCommand(const std::vector<std::wstring>& args, bool themeLoaded, bool settingsLoaded, bool configLoaded) {
    std::string json = BuildStatusJson(themeLoaded, settingsLoaded, configLoaded);
    auto statusFile = StatusFileFromArguments(args);
    if (statusFile) {
        return WriteFileBytes(*statusFile, json) ? 0 : 2;
    }

    if (AttachConsole(ATTACH_PARENT_PROCESS)) {
        DWORD written = 0;
        std::string text = json + "\r\n";
        WriteFile(GetStdHandle(STD_OUTPUT_HANDLE), text.data(), static_cast<DWORD>(text.size()), &written, nullptr);
        FreeConsole();
        return 0;
    }

    return 0;
}

bool AcquireSingleInstanceLock() {
    g_instanceMutex = CreateMutexW(nullptr, TRUE, L"Local\\RadialNativeLowResourceWheel");
    if (!g_instanceMutex) return true;
    if (GetLastError() == ERROR_ALREADY_EXISTS) {
        CloseHandle(g_instanceMutex);
        g_instanceMutex = nullptr;
        return false;
    }
    return true;
}

} // namespace

int APIENTRY wWinMain(HINSTANCE hInstance, HINSTANCE, LPWSTR, int) {
    g_instance = hInstance;
    g_dpiAwareness = ConfigureDpiAwareness();
    BYTE andMask[128];
    BYTE xorMask[128];
    std::memset(andMask, 0xff, sizeof(andMask));
    std::memset(xorMask, 0x00, sizeof(xorMask));
    g_blankCursor = CreateCursor(hInstance, 0, 0, 32, 32, andMask, xorMask);

    std::vector<std::wstring> args = CommandLineArguments();
    if (HasShutdownRequest(args)) {
        if (g_blankCursor) DestroyCursor(g_blankCursor);
        return RunShutdownCommand();
    }

    bool themeLoaded = LoadThemeConfig();
    bool settingsLoaded = LoadAppSettings();
    bool configLoaded = LoadConfig();
    if (HasStatusRequest(args)) {
        return RunStatusCommand(args, themeLoaded, settingsLoaded, configLoaded);
    }
    if (auto previewMs = PreviewDurationFromArguments(args)) {
        return RunPreviewCommand(*previewMs, HasPreviewCursorLockRequest(args), PreviewReportFileFromArguments(args));
    }
    if (!AcquireSingleInstanceLock()) {
        return 0;
    }

    std::wstring shutdownEventName = ShutdownEventNameForPath(ExePath());
    g_shutdownEvent = CreateEventW(nullptr, TRUE, FALSE, shutdownEventName.c_str());
    if (g_shutdownEvent) {
        ResetEvent(g_shutdownEvent);
    }

    if (!CreateWindows()) {
        if (g_shutdownEvent) CloseHandle(g_shutdownEvent);
        if (g_instanceMutex) CloseHandle(g_instanceMutex);
        return 1;
    }

    if (!RegisterRawInput(g_messageWindow)) {
        if (g_overlayWindow) DestroyWindow(g_overlayWindow);
        if (g_messageWindow) DestroyWindow(g_messageWindow);
        if (g_blankCursor) DestroyCursor(g_blankCursor);
        if (g_shutdownEvent) CloseHandle(g_shutdownEvent);
        if (g_instanceMutex) CloseHandle(g_instanceMutex);
        return 1;
    }
    AddTrayIcon(g_messageWindow);
    if (!InstallHooks()) {
        RemoveTrayIcon();
        if (g_overlayWindow) DestroyWindow(g_overlayWindow);
        if (g_messageWindow) DestroyWindow(g_messageWindow);
        if (g_blankCursor) DestroyCursor(g_blankCursor);
        if (g_shutdownEvent) CloseHandle(g_shutdownEvent);
        if (g_instanceMutex) CloseHandle(g_instanceMutex);
        return 1;
    }

    int result = MessageLoop();

    EndJoystickMode(false);
    UninstallHooks();
    RemoveTrayIcon();
    if (g_overlayWindow) DestroyWindow(g_overlayWindow);
    if (g_messageWindow) DestroyWindow(g_messageWindow);
    if (g_blankCursor) DestroyCursor(g_blankCursor);
    if (g_shutdownEvent) CloseHandle(g_shutdownEvent);
    if (g_instanceMutex) CloseHandle(g_instanceMutex);
    return result;
}
