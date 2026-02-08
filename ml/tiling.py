"""Extract patches from DZI tile pyramids or plain images, filter background."""

import os
import xml.etree.ElementTree as ET
from pathlib import Path

import numpy as np
from PIL import Image


def _is_background(patch: np.ndarray, threshold: float = 0.9, luminance_cutoff: int = 220) -> bool:
    """Check if a patch is mostly background (bright/white pixels)."""
    if patch.ndim == 3 and patch.shape[2] >= 3:
        # Convert to luminance: 0.299R + 0.587G + 0.114B
        lum = 0.299 * patch[:, :, 0] + 0.587 * patch[:, :, 1] + 0.114 * patch[:, :, 2]
    else:
        lum = patch[:, :, 0] if patch.ndim == 3 else patch
    bright_ratio = np.mean(lum > luminance_cutoff)
    return bright_ratio > threshold


def extract_patches_dzi(dzi_path: str, patch_size: int) -> list[dict]:
    """Extract tissue patches from a DZI pyramid.

    Reads tiles from the highest resolution level, assembles into patches
    of the given size, and filters out background patches.
    """
    tree = ET.parse(dzi_path)
    root = tree.getroot()
    # Handle namespace
    ns = ""
    if root.tag.startswith("{"):
        ns = root.tag.split("}")[0] + "}"

    tile_size = int(root.get("TileSize", "256"))
    overlap = int(root.get("Overlap", "0"))
    fmt = root.get("Format", "jpeg")
    size_el = root.find(f"{ns}Size")
    img_width = int(size_el.get("Width"))
    img_height = int(size_el.get("Height"))

    # Highest level
    max_level = int(np.ceil(np.log2(max(img_width, img_height)))) + 1
    # But actual level count may differ; find the actual highest-numbered folder
    base_dir = os.path.splitext(dzi_path)[0] + "_files"
    if not os.path.isdir(base_dir):
        return extract_patches_image(_load_dzi_full(dzi_path, base_dir, max_level, tile_size, overlap, fmt, img_width, img_height), patch_size)

    # Find actual max level directory
    level_dirs = [int(d) for d in os.listdir(base_dir) if d.isdigit()]
    if not level_dirs:
        return []
    actual_max_level = max(level_dirs)

    level_dir = os.path.join(base_dir, str(actual_max_level))
    if not os.path.isdir(level_dir):
        return []

    # Assemble full image from tiles at max level
    full_img = _assemble_level(level_dir, tile_size, overlap, fmt, img_width, img_height)

    return extract_patches_image(full_img, patch_size)


def _assemble_level(
    level_dir: str, tile_size: int, overlap: int, fmt: str,
    img_width: int, img_height: int
) -> np.ndarray:
    """Assemble all tiles at a DZI level into a full image array."""
    full = np.zeros((img_height, img_width, 3), dtype=np.uint8)
    cols = (img_width + tile_size - 1) // tile_size
    rows = (img_height + tile_size - 1) // tile_size

    for row in range(rows):
        for col in range(cols):
            tile_path = os.path.join(level_dir, f"{col}_{row}.{fmt}")
            if not os.path.exists(tile_path):
                # Try alternate extensions
                for ext in ["jpeg", "jpg", "png"]:
                    alt = os.path.join(level_dir, f"{col}_{row}.{ext}")
                    if os.path.exists(alt):
                        tile_path = alt
                        break
                else:
                    continue

            tile = np.array(Image.open(tile_path).convert("RGB"))

            # Calculate position, accounting for overlap
            x = col * tile_size
            y = row * tile_size

            # Crop overlap from non-edge tiles
            src_x0 = overlap if col > 0 else 0
            src_y0 = overlap if row > 0 else 0
            dst_x = x if col == 0 else x + 0  # overlap already accounted for in tile content

            # Simple approach: just place without overlap handling for correctness
            th, tw = tile.shape[:2]
            # Trim overlap
            crop = tile[src_y0:, src_x0:]
            ch, cw = crop.shape[:2]

            dst_x = x
            dst_y = y
            # Clamp to image bounds
            place_w = min(cw, img_width - dst_x)
            place_h = min(ch, img_height - dst_y)
            if place_w > 0 and place_h > 0:
                full[dst_y:dst_y + place_h, dst_x:dst_x + place_w] = crop[:place_h, :place_w]

    return full


def _load_dzi_full(dzi_path, base_dir, max_level, tile_size, overlap, fmt, img_width, img_height):
    """Fallback: try to load the slide as a plain image."""
    # If tiles folder doesn't exist, try treating it as a plain image reference
    img_path = os.path.splitext(dzi_path)[0]
    for ext in [".jpg", ".jpeg", ".png", ".tif", ".tiff"]:
        candidate = img_path + ext
        if os.path.exists(candidate):
            return np.array(Image.open(candidate).convert("RGB"))
    return np.zeros((img_height, img_width, 3), dtype=np.uint8)


def extract_patches_image(image: np.ndarray, patch_size: int) -> list[dict]:
    """Extract non-background patches from a numpy image array.

    Args:
        image: HxWx3 uint8 array
        patch_size: size of square patches

    Returns:
        List of dicts with keys: patch (ndarray), x, y, w, h (image coordinates)
    """
    if isinstance(image, Image.Image):
        image = np.array(image.convert("RGB"))

    h, w = image.shape[:2]
    patches = []
    for y in range(0, h, patch_size):
        for x in range(0, w, patch_size):
            ph = min(patch_size, h - y)
            pw = min(patch_size, w - x)
            patch = image[y:y + ph, x:x + pw]

            # Skip small edge patches
            if ph < patch_size // 2 or pw < patch_size // 2:
                continue

            # Skip background patches
            if _is_background(patch):
                continue

            patches.append({
                "patch": patch,
                "x": x,
                "y": y,
                "w": pw,
                "h": ph,
            })

    return patches


def load_slide_image(slide_path: str) -> np.ndarray:
    """Load a slide as a numpy array. Handles both DZI and plain images."""
    ext = os.path.splitext(slide_path)[1].lower()
    if ext == ".dzi":
        tree = ET.parse(slide_path)
        root = tree.getroot()
        ns = ""
        if root.tag.startswith("{"):
            ns = root.tag.split("}")[0] + "}"

        tile_size = int(root.get("TileSize", "256"))
        overlap = int(root.get("Overlap", "0"))
        fmt = root.get("Format", "jpeg")
        size_el = root.find(f"{ns}Size")
        img_width = int(size_el.get("Width"))
        img_height = int(size_el.get("Height"))

        base_dir = os.path.splitext(slide_path)[0] + "_files"
        if os.path.isdir(base_dir):
            level_dirs = [int(d) for d in os.listdir(base_dir) if d.isdigit()]
            if level_dirs:
                actual_max_level = max(level_dirs)
                level_dir = os.path.join(base_dir, str(actual_max_level))
                return _assemble_level(level_dir, tile_size, overlap, fmt, img_width, img_height)
        return _load_dzi_full(slide_path, base_dir, 0, tile_size, overlap, fmt, img_width, img_height)
    else:
        return np.array(Image.open(slide_path).convert("RGB"))
