"""Read ONNX model custom metadata (model_type, labels, patch_size, input_size)."""

import json
import onnxruntime as ort


def read_metadata(model_path: str) -> dict:
    """Extract custom metadata from an ONNX model file.

    Returns dict with keys: model_type, labels, patch_size, input_size, input_name, output_name.
    Missing metadata keys are returned as None.
    """
    session = ort.InferenceSession(model_path, providers=["CPUExecutionProvider"])
    meta = session.get_modelmeta()
    props = meta.custom_metadata_map

    model_type = props.get("model_type")  # "classification" or "segmentation"

    labels = None
    if "labels" in props:
        try:
            labels = json.loads(props["labels"])
        except json.JSONDecodeError:
            labels = None

    patch_size = None
    if "patch_size" in props:
        try:
            patch_size = int(props["patch_size"])
        except ValueError:
            patch_size = None

    input_size = None
    if "input_size" in props:
        try:
            input_size = json.loads(props["input_size"])
        except json.JSONDecodeError:
            input_size = None

    input_info = session.get_inputs()[0]
    output_info = session.get_outputs()[0]

    return {
        "modelType": model_type,
        "labels": labels,
        "patchSize": patch_size,
        "inputSize": input_size,
        "inputName": input_info.name,
        "inputShape": input_info.shape,
        "outputName": output_info.name,
        "outputShape": output_info.shape,
    }
