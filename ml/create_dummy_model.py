"""Generate a dummy ONNX classification model for testing the full pipeline.

The model takes a 256x256 RGB image and outputs 2-class probabilities.
It uses random weights so predictions are meaningless but structurally correct.

Usage:
    python -m ml.create_dummy_model [output_path]
"""

import sys
import json
import numpy as np

try:
    import onnx
    from onnx import helper, TensorProto, numpy_helper
except ImportError:
    sys.exit("onnx package required: pip install onnx")


def create_dummy_model(output_path: str = "dummy_model.onnx"):
    np.random.seed(42)
    input_h, input_w = 256, 256
    num_classes = 2
    labels = ["background", "tumor"]

    # Input: [1, 3, 256, 256]
    X = helper.make_tensor_value_info("input", TensorProto.FLOAT, [1, 3, input_h, input_w])

    # Simple architecture: global average pool -> flatten -> matmul -> softmax
    # GlobalAveragePool: [1,3,256,256] -> [1,3,1,1]
    gap = helper.make_node("GlobalAveragePool", ["input"], ["gap_out"])

    # Reshape: [1,3,1,1] -> [1,3]
    shape_val = numpy_helper.from_array(np.array([1, 3], dtype=np.int64), name="shape")
    reshape = helper.make_node("Reshape", ["gap_out", "shape"], ["flat"])

    # MatMul: [1,3] x [3,2] -> [1,2]
    weights = np.random.randn(3, num_classes).astype(np.float32) * 0.1
    W = numpy_helper.from_array(weights, name="weights")
    matmul = helper.make_node("MatMul", ["flat", "weights"], ["logits"])

    # Softmax
    softmax = helper.make_node("Softmax", ["logits"], ["output"], axis=1)

    # Output: [1, 2]
    Y = helper.make_tensor_value_info("output", TensorProto.FLOAT, [1, num_classes])

    graph = helper.make_graph(
        [gap, reshape, matmul, softmax],
        "dummy_classifier",
        [X],
        [Y],
        initializer=[shape_val, W],
    )

    model = helper.make_model(graph, opset_imports=[helper.make_opsetid("", 13)])
    model.ir_version = 7

    # Add custom metadata
    meta = model.metadata_props
    meta.append(onnx.StringStringEntryProto(key="model_type", value="classification"))
    meta.append(onnx.StringStringEntryProto(key="labels", value=json.dumps(labels)))
    meta.append(onnx.StringStringEntryProto(key="patch_size", value="256"))
    meta.append(onnx.StringStringEntryProto(key="input_size", value=json.dumps([input_h, input_w])))

    onnx.checker.check_model(model)
    onnx.save(model, output_path)
    print(f"Saved dummy model to {output_path}")


if __name__ == "__main__":
    path = sys.argv[1] if len(sys.argv) > 1 else "dummy_model.onnx"
    create_dummy_model(path)
