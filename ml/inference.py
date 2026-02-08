"""ML inference CLI entry point.

Usage:
    python -m ml.inference --model path.onnx --mode metadata
    python -m ml.inference --model path.onnx --mode single --slide path.dzi
    python -m ml.inference --model path.onnx --mode batch --batch-folder /folder

Optional flags:
    --patch-size 256
    --model-type classification|segmentation
    --labels '["background","tumor"]'
    --confidence-threshold 0.5
"""

import argparse
import json
import os
import sys
import glob as glob_mod

import numpy as np
import onnxruntime as ort
from PIL import Image

from .model_meta import read_metadata
from .tiling import extract_patches_dzi, extract_patches_image, load_slide_image
from .postprocess import postprocess_classification, postprocess_segmentation


def emit_progress(current: int, total: int, message: str, phase: str = "inference"):
    """Write a progress event to stderr (read by Tauri backend)."""
    event = {"type": "progress", "current": current, "total": total, "message": message, "phase": phase}
    sys.stderr.write(json.dumps(event) + "\n")
    sys.stderr.flush()


def preprocess_patch(patch: np.ndarray, input_size: list[int]) -> np.ndarray:
    """Preprocess a patch for ONNX inference.

    Resize to input_size, float32, ImageNet normalize, CHW format.
    Returns array of shape [1, 3, H, W].
    """
    h, w = input_size
    img = Image.fromarray(patch).resize((w, h), Image.BILINEAR)
    arr = np.array(img, dtype=np.float32) / 255.0

    # ImageNet normalization
    mean = np.array([0.485, 0.456, 0.406], dtype=np.float32)
    std = np.array([0.229, 0.224, 0.225], dtype=np.float32)
    arr = (arr - mean) / std

    # HWC -> CHW
    arr = arr.transpose(2, 0, 1)
    return arr[np.newaxis]  # Add batch dimension


def run_inference_single(
    session: ort.InferenceSession,
    slide_path: str,
    model_type: str,
    labels: list[str],
    patch_size: int,
    input_size: list[int],
    confidence_threshold: float,
    input_name: str,
    output_name: str,
) -> dict:
    """Run inference on a single slide and return results."""
    emit_progress(0, 1, "Loading slide...", "loading")

    # Extract patches
    ext = os.path.splitext(slide_path)[1].lower()
    if ext == ".dzi":
        patches = extract_patches_dzi(slide_path, patch_size)
    else:
        image = np.array(Image.open(slide_path).convert("RGB"))
        patches = extract_patches_image(image, patch_size)

    total = len(patches)
    if total == 0:
        return {
            "status": "success",
            "slidePath": slide_path,
            "modelType": model_type,
            "labels": labels,
            "isPositive": False,
            "regions": [],
            "summary": {
                "totalPatches": 0,
                "positivePatches": 0,
                "positiveRatio": 0.0,
                "perLabel": {},
            },
        }

    emit_progress(0, total, f"Running inference on {total} patches...", "inference")

    # Detect if model supports dynamic batching
    input_shape = session.get_inputs()[0].shape
    supports_batch = not isinstance(input_shape[0], int) or input_shape[0] != 1
    batch_size = 32 if supports_batch else 1
    patch_results = []

    for i in range(0, total, batch_size):
        batch_patches = patches[i:i + batch_size]
        batch_inputs = np.concatenate(
            [preprocess_patch(p["patch"], input_size) for p in batch_patches],
            axis=0,
        )

        if supports_batch:
            outputs = session.run([output_name], {input_name: batch_inputs})[0]
        else:
            # Run one at a time and stack results
            results_list = []
            for k in range(len(batch_patches)):
                single_input = batch_inputs[k:k + 1]
                out = session.run([output_name], {input_name: single_input})[0]
                results_list.append(out[0])
            outputs = np.array(results_list)

        for j, p in enumerate(batch_patches):
            probs = outputs[j]

            if model_type == "classification":
                label_idx = int(np.argmax(probs))
                confidence = float(probs[label_idx])
                patch_results.append({
                    "x": p["x"],
                    "y": p["y"],
                    "w": p["w"],
                    "h": p["h"],
                    "label_idx": label_idx,
                    "confidence": confidence,
                    "probabilities": probs.tolist(),
                })
            else:
                # Segmentation: output is a mask
                patch_results.append({
                    "x": p["x"],
                    "y": p["y"],
                    "w": p["w"],
                    "h": p["h"],
                    "mask": probs,
                })

        done = min(i + batch_size, total)
        emit_progress(done, total, f"Processed {done}/{total} patches", "inference")

    # Postprocess
    emit_progress(total, total, "Postprocessing results...", "postprocess")

    if model_type == "classification":
        regions = postprocess_classification(patch_results, labels, confidence_threshold, patch_size)
    else:
        image_arr = load_slide_image(slide_path)
        img_h, img_w = image_arr.shape[:2]
        regions = postprocess_segmentation(patch_results, labels, img_w, img_h, confidence_threshold)

    # Summary
    positive_patches = sum(
        1 for p in patch_results
        if model_type == "classification" and p.get("label_idx", 0) != 0 and p.get("confidence", 0) >= confidence_threshold
    )

    per_label = {}
    if model_type == "classification":
        for p in patch_results:
            idx = p.get("label_idx", 0)
            if idx == 0:
                continue
            lbl = labels[idx] if idx < len(labels) else f"class_{idx}"
            if lbl not in per_label:
                per_label[lbl] = {"count": 0, "avgConfidence": 0.0}
            per_label[lbl]["count"] += 1
            per_label[lbl]["avgConfidence"] += p["confidence"]
        for lbl in per_label:
            cnt = per_label[lbl]["count"]
            per_label[lbl]["avgConfidence"] = round(per_label[lbl]["avgConfidence"] / cnt, 4) if cnt > 0 else 0

    return {
        "status": "success",
        "slidePath": slide_path,
        "modelType": model_type,
        "labels": labels,
        "isPositive": len(regions) > 0,
        "regions": regions,
        "summary": {
            "totalPatches": total,
            "positivePatches": positive_patches,
            "positiveRatio": round(positive_patches / total, 4) if total > 0 else 0.0,
            "perLabel": per_label,
        },
    }


def find_slides_in_folder(folder: str) -> list[str]:
    """Find all slide files (DZI + images) in a folder."""
    extensions = ["*.dzi", "*.jpg", "*.jpeg", "*.png", "*.tif", "*.tiff"]
    slides = []
    for ext in extensions:
        slides.extend(glob_mod.glob(os.path.join(folder, ext)))
        slides.extend(glob_mod.glob(os.path.join(folder, "**", ext), recursive=True))
    # Deduplicate and sort
    return sorted(set(slides))


def main():
    parser = argparse.ArgumentParser(description="ML inference for WSI Viewer")
    parser.add_argument("--model", required=True, help="Path to ONNX model")
    parser.add_argument("--mode", required=True, choices=["metadata", "single", "batch"])
    parser.add_argument("--slide", help="Path to slide (single mode)")
    parser.add_argument("--batch-folder", help="Folder with slides (batch mode)")
    parser.add_argument("--patch-size", type=int, help="Override patch size")
    parser.add_argument("--model-type", choices=["classification", "segmentation"], help="Override model type")
    parser.add_argument("--labels", help="Override labels as JSON array")
    parser.add_argument("--confidence-threshold", type=float, default=0.5)
    args = parser.parse_args()

    # Read model metadata
    try:
        meta = read_metadata(args.model)
    except Exception as e:
        print(json.dumps({"status": "error", "error": f"Failed to read model: {e}"}))
        sys.exit(1)

    if args.mode == "metadata":
        print(json.dumps({"status": "success", **meta}))
        return

    # Resolve effective parameters
    model_type = args.model_type or meta.get("modelType") or "classification"
    patch_size = args.patch_size or meta.get("patchSize") or 256
    input_size = meta.get("inputSize") or [patch_size, patch_size]
    input_name = meta.get("inputName", "input")
    output_name = meta.get("outputName", "output")

    if args.labels:
        try:
            labels = json.loads(args.labels)
        except json.JSONDecodeError:
            labels = ["background", "positive"]
    else:
        labels = meta.get("labels") or ["background", "positive"]

    # Create inference session
    try:
        session = ort.InferenceSession(args.model, providers=["CPUExecutionProvider"])
    except Exception as e:
        print(json.dumps({"status": "error", "error": f"Failed to load model: {e}"}))
        sys.exit(1)

    if args.mode == "single":
        if not args.slide:
            print(json.dumps({"status": "error", "error": "No --slide provided for single mode"}))
            sys.exit(1)
        result = run_inference_single(
            session, args.slide, model_type, labels,
            patch_size, input_size, args.confidence_threshold,
            input_name, output_name,
        )
        print(json.dumps(result))

    elif args.mode == "batch":
        if not args.batch_folder:
            print(json.dumps({"status": "error", "error": "No --batch-folder provided for batch mode"}))
            sys.exit(1)

        slides = find_slides_in_folder(args.batch_folder)
        if not slides:
            print(json.dumps({"status": "error", "error": f"No slides found in {args.batch_folder}"}))
            sys.exit(1)

        emit_progress(0, len(slides), f"Starting batch: {len(slides)} slides", "batch")

        results = []
        for si, slide_path in enumerate(slides):
            emit_progress(si, len(slides), f"Processing {os.path.basename(slide_path)}...", "batch")
            try:
                result = run_inference_single(
                    session, slide_path, model_type, labels,
                    patch_size, input_size, args.confidence_threshold,
                    input_name, output_name,
                )
                results.append({
                    "slidePath": slide_path,
                    "slideName": os.path.basename(slide_path),
                    "isPositive": result["isPositive"],
                    "regions": result["regions"],
                    "summary": result["summary"],
                    "error": None,
                })
            except Exception as e:
                results.append({
                    "slidePath": slide_path,
                    "slideName": os.path.basename(slide_path),
                    "isPositive": False,
                    "regions": [],
                    "summary": None,
                    "error": str(e),
                })

        emit_progress(len(slides), len(slides), "Batch complete", "batch")
        print(json.dumps({"status": "success", "results": results}))


if __name__ == "__main__":
    main()
