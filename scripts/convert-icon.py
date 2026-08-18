import sys
import os
from PIL import Image

def process_icon(source_path):
    if not os.path.exists(source_path):
        print(f"Error: Source image path '{source_path}' does not exist.")
        sys.exit(1)

    print(f"Loading source image from: {source_path}")
    img = Image.open(source_path).convert("RGBA")

    # Define targets
    tauri_icons_dir = os.path.abspath("src-tauri/icons")
    public_dir = os.path.abspath("public")

    os.makedirs(tauri_icons_dir, exist_ok=True)
    os.makedirs(public_dir, exist_ok=True)

    # Output targets specification
    # (filepath, width, height)
    targets = [
        (os.path.join(tauri_icons_dir, "32x32.png"), 32, 32),
        (os.path.join(tauri_icons_dir, "128x128.png"), 128, 128),
        (os.path.join(tauri_icons_dir, "128x128@2x.png"), 256, 256),
        (os.path.join(tauri_icons_dir, "icon.png"), 512, 512),
        (os.path.join(public_dir, "tray-icon.png"), 32, 32),
    ]

    for path, w, h in targets:
        resized = img.resize((w, h), Image.Resampling.LANCZOS)
        resized.save(path, format="PNG")
        print(f"Generated PNG: {path} ({w}x{h})")

    # Generate multi-size ICO
    ico_sizes = [(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    
    tauri_ico_path = os.path.join(tauri_icons_dir, "icon.ico")
    public_ico_path = os.path.join(public_dir, "icon.ico")

    img.save(tauri_ico_path, format="ICO", sizes=ico_sizes)
    print(f"Generated ICO: {tauri_ico_path} with sizes {ico_sizes}")

    img.save(public_ico_path, format="ICO", sizes=ico_sizes)
    print(f"Generated ICO: {public_ico_path} with sizes {ico_sizes}")

    print("\nIcon conversion completed successfully!")

if __name__ == "__main__":
    if len(sys.argv) > 1:
        src = sys.argv[1]
    else:
        src = r"C:\Users\hp\.gemini\antigravity\brain\0f113431-411a-4e62-9054-5d6714410202\hd_radial_joystick_logo_1786610068167.jpg"
    process_icon(src)
