"""Postprocessing for classification and segmentation model outputs.

Classification: predicted label per patch -> filter by confidence ->
connected-component grouping of adjacent positive patches -> convex hull polygon.

Segmentation: per-patch probability masks -> stitch into full mask -> threshold ->
morphological closing -> contours -> simplified polygons.
"""

import numpy as np
from scipy import ndimage
from skimage.measure import find_contours

LABEL_COLORS = {
    "tumor": "#e74c5e",
    "stroma": "#4caf80",
    "necrosis": "#e6a23c",
    "immune": "#9c6ade",
}

FALLBACK_COLORS = [
    "#4a9eff", "#f06292", "#26c6da", "#ff8a65",
    "#ab47bc", "#66bb6a", "#ffa726", "#78909c",
]


def get_label_color(label: str) -> str:
    if label.lower() in LABEL_COLORS:
        return LABEL_COLORS[label.lower()]
    # Deterministic fallback based on label hash
    idx = hash(label) % len(FALLBACK_COLORS)
    return FALLBACK_COLORS[idx]


def _douglas_peucker(points: list[list[float]], tolerance: float = 2.0) -> list[list[float]]:
    """Simplify polygon using Douglas-Peucker algorithm."""
    if len(points) <= 3:
        return points

    # Find the point with maximum distance from the line between first and last
    start = np.array(points[0])
    end = np.array(points[-1])
    line_vec = end - start
    line_len = np.linalg.norm(line_vec)

    if line_len < 1e-10:
        return [points[0], points[-1]]

    line_unit = line_vec / line_len
    max_dist = 0.0
    max_idx = 0

    for i in range(1, len(points) - 1):
        pt = np.array(points[i])
        proj = np.dot(pt - start, line_unit)
        proj = max(0, min(line_len, proj))
        closest = start + proj * line_unit
        dist = np.linalg.norm(pt - closest)
        if dist > max_dist:
            max_dist = dist
            max_idx = i

    if max_dist > tolerance:
        left = _douglas_peucker(points[:max_idx + 1], tolerance)
        right = _douglas_peucker(points[max_idx:], tolerance)
        return left[:-1] + right
    else:
        return [points[0], points[-1]]


def _convex_hull_2d(points: np.ndarray) -> list[list[float]]:
    """Compute 2D convex hull of a set of points using Graham scan."""
    if len(points) < 3:
        return points.tolist()

    # Find lowest-leftmost point
    start_idx = np.lexsort((points[:, 0], points[:, 1]))[0]
    start = points[start_idx]

    # Sort by polar angle from start
    diff = points - start
    angles = np.arctan2(diff[:, 1], diff[:, 0])
    dists = np.linalg.norm(diff, axis=1)
    order = np.lexsort((dists, angles))
    sorted_pts = points[order]

    hull = []
    for pt in sorted_pts:
        while len(hull) >= 2:
            # Cross product to check turn direction
            v1 = hull[-1] - hull[-2]
            v2 = pt - hull[-2]
            cross = v1[0] * v2[1] - v1[1] * v2[0]
            if cross <= 0:
                hull.pop()
            else:
                break
        hull.append(pt)

    return [p.tolist() for p in hull]


def postprocess_classification(
    patch_results: list[dict],
    labels: list[str],
    confidence_threshold: float = 0.5,
    patch_size: int = 256,
) -> list[dict]:
    """Group classified patches into convex hull polygon regions.

    Args:
        patch_results: list of {x, y, w, h, label_idx, confidence, probabilities}
        labels: list of label names
        confidence_threshold: minimum confidence to consider a patch positive
        patch_size: size of each patch for adjacency calculation

    Returns:
        list of region dicts: {label, color, confidence, points}
    """
    background_idx = 0  # Assume index 0 is background
    regions = []

    # Group positive patches by predicted label
    label_patches = {}
    for p in patch_results:
        idx = p["label_idx"]
        if idx == background_idx:
            continue
        if p["confidence"] < confidence_threshold:
            continue
        label = labels[idx] if idx < len(labels) else f"class_{idx}"
        if label not in label_patches:
            label_patches[label] = []
        label_patches[label].append(p)

    for label, patches in label_patches.items():
        if not patches:
            continue

        # Connected-component grouping based on adjacency
        components = _group_adjacent_patches(patches, patch_size)

        for component in components:
            # Collect corner points of all patches in this component
            corner_points = []
            confidences = []
            for p in component:
                x, y, w, h = p["x"], p["y"], p["w"], p["h"]
                corner_points.extend([
                    [x, y], [x + w, y], [x + w, y + h], [x, y + h]
                ])
                confidences.append(p["confidence"])

            corner_points = np.array(corner_points)
            hull = _convex_hull_2d(corner_points)

            # Simplify
            if len(hull) > 4:
                hull = _douglas_peucker(hull, tolerance=patch_size * 0.1)

            # Close polygon
            if hull and hull[0] != hull[-1]:
                hull.append(hull[0])

            avg_confidence = float(np.mean(confidences))
            regions.append({
                "label": label,
                "color": get_label_color(label),
                "confidence": round(avg_confidence, 4),
                "points": [{"x": p[0], "y": p[1]} for p in hull],
            })

    return regions


def _group_adjacent_patches(patches: list[dict], patch_size: int) -> list[list[dict]]:
    """Group patches into connected components based on spatial adjacency."""
    if not patches:
        return []

    # Create a grid map for adjacency lookup
    grid = {}
    for p in patches:
        col = p["x"] // patch_size
        row = p["y"] // patch_size
        grid[(col, row)] = p

    visited = set()
    components = []

    for key, patch in grid.items():
        if key in visited:
            continue
        # BFS to find connected component
        component = []
        queue = [key]
        while queue:
            k = queue.pop(0)
            if k in visited:
                continue
            if k not in grid:
                continue
            visited.add(k)
            component.append(grid[k])
            col, row = k
            for dc, dr in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
                neighbor = (col + dc, row + dr)
                if neighbor in grid and neighbor not in visited:
                    queue.append(neighbor)
        if component:
            components.append(component)

    return components


def postprocess_segmentation(
    patch_masks: list[dict],
    labels: list[str],
    image_width: int,
    image_height: int,
    confidence_threshold: float = 0.5,
) -> list[dict]:
    """Stitch per-patch segmentation masks and extract contour polygons.

    Args:
        patch_masks: list of {x, y, w, h, mask} where mask is HxW probability array
        labels: list of label names (index 0 = background)
        image_width, image_height: full image dimensions
        confidence_threshold: threshold for mask binarization

    Returns:
        list of region dicts: {label, color, confidence, points}
    """
    regions = []
    num_classes = len(labels)

    # For each non-background class, stitch a full probability mask
    for cls_idx in range(1, num_classes):
        full_mask = np.zeros((image_height, image_width), dtype=np.float32)
        count_mask = np.zeros((image_height, image_width), dtype=np.float32)

        for pm in patch_masks:
            x, y, w, h = pm["x"], pm["y"], pm["w"], pm["h"]
            mask = pm["mask"]
            if mask.ndim > 2:
                # Multi-class mask: take the channel for this class
                if cls_idx < mask.shape[0]:
                    cls_mask = mask[cls_idx]
                else:
                    continue
            else:
                cls_mask = mask

            # Resize mask to patch dimensions if needed
            mh, mw = cls_mask.shape
            if mh != h or mw != w:
                from PIL import Image as PILImage
                cls_mask = np.array(PILImage.fromarray(cls_mask).resize((w, h)))

            full_mask[y:y + h, x:x + w] += cls_mask[:h, :w]
            count_mask[y:y + h, x:x + w] += 1.0

        # Average overlapping regions
        valid = count_mask > 0
        full_mask[valid] /= count_mask[valid]

        # Threshold
        binary = full_mask > confidence_threshold

        # Morphological closing to clean up
        struct = ndimage.generate_binary_structure(2, 2)
        binary = ndimage.binary_closing(binary, structure=struct, iterations=2)
        binary = ndimage.binary_fill_holes(binary)

        # Find contours
        contours = find_contours(binary.astype(float), 0.5)

        label = labels[cls_idx] if cls_idx < len(labels) else f"class_{cls_idx}"

        for contour in contours:
            if len(contour) < 3:
                continue
            # contour is Nx2 array of (row, col) = (y, x)
            points = [[float(c[1]), float(c[0])] for c in contour]

            # Simplify
            points = _douglas_peucker(points, tolerance=3.0)
            if len(points) < 3:
                continue

            # Close polygon
            if points[0] != points[-1]:
                points.append(points[0])

            # Estimate confidence from the mask values within the contour region
            mask_vals = full_mask[binary]
            avg_conf = float(np.mean(mask_vals)) if len(mask_vals) > 0 else confidence_threshold

            regions.append({
                "label": label,
                "color": get_label_color(label),
                "confidence": round(avg_conf, 4),
                "points": [{"x": p[0], "y": p[1]} for p in points],
            })

    return regions
