import os
import sys
from PIL import Image, ImageDraw

def process_circular_icon(src_path):
    if not os.path.exists(src_path):
        print(f"Error: {src_path} not found")
        sys.exit(1)

    print(f"Processing source image: {src_path}")
    img = Image.open(src_path).convert("RGBA")
    width, height = img.size

    # Detect bounding box of the central icon (pixels darker than background)
    # Background is light ~240-255
    pixels = img.load()
    min_x, max_x = width, 0
    min_y, max_y = height, 0

    for y in range(height):
        for x in range(width):
            r, g, b, a = pixels[x, y]
            brightness = (r + g + b) / 3
            if brightness < 220:  # Darker stroke/dot pixel
                if x < min_x: min_x = x
                if x > max_x: max_x = x
                if y < min_y: min_y = y
                if y > max_y: max_y = y

    print(f"Detected icon bounds: x=[{min_x}, {max_x}], y=[{min_y}, {max_y}]")
    content_w = max_x - min_x
    content_h = max_y - min_y
    center_x = (min_x + max_x) / 2.0
    center_y = (min_y + max_y) / 2.0

    # Determine circular crop radius: cover the icon with a tight, aesthetically pleasing margin (~15% padding)
    icon_max_dim = max(content_w, content_h)
    crop_radius = (icon_max_dim / 2.0) * 1.18
    crop_size = int(crop_radius * 2)

    # Crop square around center
    left = int(round(center_x - crop_radius))
    top = int(round(center_y - crop_radius))
    right = left + crop_size
    bottom = top + crop_size

    # Ensure within image bounds
    cropped = img.crop((left, top, right, bottom))
    cropped = cropped.resize((1024, 1024), Image.Resampling.LANCZOS)

    # Create supersampled anti-aliased circular alpha mask (4x scale)
    scale = 4
    mask_size = 1024 * scale
    mask = Image.new("L", (mask_size, mask_size), 0)
    draw = ImageDraw.Draw(mask)
    # Draw smooth filled circle
    margin = 4 * scale
    draw.ellipse((margin, margin, mask_size - margin, mask_size - margin), fill=255)
    mask = mask.resize((1024, 1024), Image.Resampling.LANCZOS)

    # Apply mask to alpha channel
    final_img = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    final_img.paste(cropped, (0, 0))
    final_img.putalpha(mask)

    # Output paths
    tauri_icons_dir = os.path.abspath("src-tauri/icons")
    public_dir = os.path.abspath("public")
    artifacts_dir = r"C:\Users\hp\.gemini\antigravity\brain\0f113431-411a-4e62-9054-5d6714410202"

    os.makedirs(tauri_icons_dir, exist_ok=True)
    os.makedirs(public_dir, exist_ok=True)

    # Save high-res PNG
    circle_hd_path = os.path.join(artifacts_dir, "circle_monogram_icon.png")
    final_img.save(circle_hd_path, format="PNG")
    print(f"Saved circular HD icon: {circle_hd_path}")

    # Generate standard Tauri and Web PNG icons
    png_targets = [
        (os.path.join(tauri_icons_dir, "32x32.png"), 32, 32),
        (os.path.join(tauri_icons_dir, "128x128.png"), 128, 128),
        (os.path.join(tauri_icons_dir, "128x128@2x.png"), 256, 256),
        (os.path.join(tauri_icons_dir, "icon.png"), 512, 512),
        (os.path.join(public_dir, "tray-icon.png"), 32, 32),
    ]

    for path, w, h in png_targets:
        resized = final_img.resize((w, h), Image.Resampling.LANCZOS)
        resized.save(path, format="PNG")
        print(f"Generated PNG: {path} ({w}x{h})")

    # Generate multi-size ICO with transparency
    ico_sizes = [(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    tauri_ico_path = os.path.join(tauri_icons_dir, "icon.ico")
    public_ico_path = os.path.join(public_dir, "icon.ico")

    # Convert to ICO
    final_img.save(tauri_ico_path, format="ICO", sizes=ico_sizes)
    print(f"Generated ICO: {tauri_ico_path}")
    final_img.save(public_ico_path, format="ICO", sizes=ico_sizes)
    print(f"Generated ICO: {public_ico_path}")

    print("\nCircular icon cropping and conversion complete!")

if __name__ == "__main__":
    src = r"C:\Users\hp\.gemini\antigravity\brain\0f113431-411a-4e62-9054-5d6714410202\monogram_light_icon_1786614626539.jpg"
    if len(sys.argv) > 1:
        src = sys.argv[1]
    process_circular_icon(src)
